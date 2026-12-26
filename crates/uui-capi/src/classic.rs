// SPDX-License-Identifier: MPL-2.0

//! A window that answers as the control of Windows it takes the place of: the messages of `EDIT` for a text field, those of
//! `BUTTON` for a button or a check box, and `WM_COMMAND` to the window around when something happens. A wrapper over the
//! class of its own toolkit (`TEdit`, `TextBox`) keeps all that this class does, because it does it by these messages.
//!
//! What each one promises is in the reference that Microsoft publishes; where it does not say, a test asks a control of the
//! system beside ours (`tests/classic.rs`).

use std::cell::{Cell, RefCell};

use uui_core::{AccessText, Event, Key, Mods, NodeId, Ui};
use uui_inputs::{Case, TextField};
use uui_platform_win32::{Content, Surface};

use crate::props::{CHECKED, DEFAULT, ENABLED, MAX_LENGTH, PASSWORD, PLACEHOLDER, READ_ONLY, TEXT};
use crate::tree::Tree;
use crate::{ansi, kinds};

type Handle = isize;

#[link(name = "user32")]
unsafe extern "system" {
    fn DefWindowProcW(hwnd: Handle, message: u32, w: usize, l: isize) -> isize;
    fn SendMessageW(hwnd: Handle, message: u32, w: usize, l: isize) -> isize;
    fn GetParent(hwnd: Handle) -> Handle;
    fn GetDlgCtrlID(hwnd: Handle) -> i32;
    fn GetWindowLongW(hwnd: Handle, what: i32) -> i32;
    fn SetWindowLongW(hwnd: Handle, what: i32, value: i32) -> i32;
    fn IsWindowEnabled(hwnd: Handle) -> i32;
    fn IsWindowUnicode(hwnd: Handle) -> i32;
    fn SetFocus(hwnd: Handle) -> Handle;
    fn GetFocus() -> Handle;
    fn GetKeyState(key: i32) -> i16;
}

const WM_SETFOCUS: u32 = 0x07;
const WM_KILLFOCUS: u32 = 0x08;
const WM_ENABLE: u32 = 0x0A;
const WM_SETTEXT: u32 = 0x0C;
const WM_GETTEXT: u32 = 0x0D;
const WM_GETTEXTLENGTH: u32 = 0x0E;
const WM_SETFONT: u32 = 0x30;
const WM_GETFONT: u32 = 0x31;
const WM_STYLECHANGED: u32 = 0x7D;
const WM_GETDLGCODE: u32 = 0x87;
const WM_KEYDOWN: u32 = 0x100;
const WM_CHAR: u32 = 0x102;
const WM_COMMAND: u32 = 0x111;
const WM_LBUTTONDOWN: u32 = 0x201;
const WM_LBUTTONDBLCLK: u32 = 0x203;
const WM_CUT: u32 = 0x300;
const WM_COPY: u32 = 0x301;
const WM_PASTE: u32 = 0x302;
const WM_CLEAR: u32 = 0x303;
const WM_UNDO: u32 = 0x304;

const EM_GETSEL: u32 = 0xB0;
const EM_SETSEL: u32 = 0xB1;
const EM_SCROLLCARET: u32 = 0xB7;
const EM_GETMODIFY: u32 = 0xB8;
const EM_SETMODIFY: u32 = 0xB9;
const EM_GETLINECOUNT: u32 = 0xBA;
const EM_LINEINDEX: u32 = 0xBB;
const EM_LINELENGTH: u32 = 0xC1;
const EM_REPLACESEL: u32 = 0xC2;
const EM_GETLINE: u32 = 0xC4;
const EM_LIMITTEXT: u32 = 0xC5;
const EM_CANUNDO: u32 = 0xC6;
const EM_UNDO: u32 = 0xC7;
const EM_LINEFROMCHAR: u32 = 0xC9;
const EM_SETPASSWORDCHAR: u32 = 0xCC;
const EM_EMPTYUNDOBUFFER: u32 = 0xCD;
const EM_GETFIRSTVISIBLELINE: u32 = 0xCE;
const EM_SETREADONLY: u32 = 0xCF;
const EM_GETPASSWORDCHAR: u32 = 0xD2;
const EM_GETLIMITTEXT: u32 = 0xD5;
const EM_POSFROMCHAR: u32 = 0xD6;
const EM_CHARFROMPOS: u32 = 0xD7;
const EM_SETCUEBANNER: u32 = 0x1501;
const EM_GETCUEBANNER: u32 = 0x1502;

const BM_GETCHECK: u32 = 0xF0;
const BM_SETCHECK: u32 = 0xF1;
const BM_GETSTATE: u32 = 0xF2;
const BM_SETSTATE: u32 = 0xF3;
const BM_SETSTYLE: u32 = 0xF4;
const BM_CLICK: u32 = 0xF5;

const BN_CLICKED: u32 = 0;
const EN_SETFOCUS: u32 = 0x100;
const EN_KILLFOCUS: u32 = 0x200;
const EN_CHANGE: u32 = 0x300;
const EN_UPDATE: u32 = 0x400;
const EN_MAXTEXT: u32 = 0x501;

const GWL_STYLE: i32 = -16;
const ES_UPPERCASE: i32 = 0x08;
const ES_LOWERCASE: i32 = 0x10;
const ES_PASSWORD: i32 = 0x20;
const ES_READONLY: i32 = 0x800;
const ES_NUMBER: i32 = 0x2000;

/// The most characters written by the user before anybody says another number (asked of a control of the system), and what 0 means.
const FIRST_LIMIT: usize = 30_000;
const NO_LIMIT: usize = 0x7FFF_FFFE;

#[derive(Clone, Copy, PartialEq, Eq)]
enum What {
    Edit,
    Push,
    Check,
}

/// What a message is for.
pub enum Take {
    /// It has this answer.
    Answer(isize),
    /// The surface sees it.
    Surface,
    /// Nobody of ours does.
    Window,
}

/// The control in a window.
pub struct Classic {
    hwnd: Handle,
    component: u32,
    node: NodeId,
    what: What,
    /// With the "&" of its letter, as it was given to a button.
    caption: RefCell<String>,
    /// Of a check box: 0, 1, or 2 for neither. The component turns by itself, and this is what counts.
    checked: Cell<i32>,
    pushed: Cell<bool>,
    modified: Cell<bool>,
    limit: Cell<usize>,
    /// Kept to be told: the theme has its own.
    font: Cell<usize>,
    bullet: Cell<usize>,
    /// First half of a character, in a window of ANSI or outside the basic plane.
    lead: Cell<Option<u8>>,
    high: Cell<Option<u16>>,
}

fn field(ui: &mut Ui, node: NodeId) -> Option<&mut TextField> {
    ui.get_mut::<TextField>(node)
}

/// What is written on a button, without the marks of its letter.
pub fn plain(caption: &str) -> String {
    let mut out = String::with_capacity(caption.len());
    let mut chars = caption.chars();
    while let Some(c) = chars.next() {
        if c != '&' {
            out.push(c);
        } else if let Some(next) = chars.next() {
            out.push(next);
        }
    }
    out
}

fn pair(low: usize, high: usize) -> isize {
    (low & 0xFFFF | (high & 0xFFFF) << 16) as isize
}

impl Classic {
    /// Over a component just made, with what its window had until now: the text, the style, whether it is enabled.
    pub fn new(s: &Surface, component: u32, kind: u32) -> Option<Classic> {
        let what = match kind {
            1 => What::Push,
            4 => What::Check,
            13 => What::Edit,
            _ => return None,
        };
        let node = s.read(|c| tree(c).and_then(|t| t.node(component).ok())).flatten()?;
        let hwnd = s.handle();
        let c = Classic {
            hwnd,
            component,
            node,
            what,
            caption: RefCell::default(),
            checked: Cell::new(0),
            pushed: Cell::new(false),
            modified: Cell::new(false),
            limit: Cell::new(FIRST_LIMIT),
            font: Cell::new(0),
            bullet: Cell::new(0),
            lead: Cell::new(None),
            high: Cell::new(None),
        };
        // SAFETY: what the system keeps of our window, asked without its procedure: it would come back here.
        let (text, enabled) = unsafe {
            let mut units = vec![0u16; DefWindowProcW(hwnd, WM_GETTEXTLENGTH, 0, 0).max(0) as usize + 1];
            let n = DefWindowProcW(hwnd, WM_GETTEXT, units.len(), units.as_mut_ptr() as isize);
            (String::from_utf16_lossy(&units[..n.clamp(0, units.len() as isize) as usize]), IsWindowEnabled(hwnd) != 0)
        };
        c.put_text(s, &text);
        let style = c.style();
        s.change(|x| {
            let Some(t) = tree(x) else { return };
            _ = t.set_int(component, ENABLED, enabled.into());
            if what == What::Push {
                _ = t.set_int(component, DEFAULT, (style & 0xF == 1).into());
            }
            if what == What::Edit {
                _ = t.set_int(component, READ_ONLY, (style & ES_READONLY != 0).into());
                _ = t.set_int(component, PASSWORD, (style & ES_PASSWORD != 0).into());
                _ = t.set_int(component, MAX_LENGTH, FIRST_LIMIT as i32);
            }
        });
        if style & ES_PASSWORD != 0 && what == What::Edit {
            c.bullet.set('*' as usize);
        }
        Some(c)
    }

    fn style(&self) -> i32 {
        // SAFETY: only asks.
        unsafe { GetWindowLongW(self.hwnd, GWL_STYLE) }
    }

    fn set_style(&self, style: i32) {
        // SAFETY: our window.
        unsafe { SetWindowLongW(self.hwnd, GWL_STYLE, style) };
    }

    fn unicode(&self) -> bool {
        // SAFETY: only asks.
        unsafe { IsWindowUnicode(self.hwnd) != 0 }
    }

    fn take_focus(&self) {
        // SAFETY: our window; whoever had the focus may answer with a dialog, and the press goes on after it.
        unsafe {
            if GetFocus() != self.hwnd {
                SetFocus(self.hwnd);
            }
        }
    }

    /// Tells the window around. Nothing of ours is in use: it may do anything.
    fn tell(&self, what: u32) {
        // SAFETY: a message to the window around, with ours.
        unsafe { SendMessageW(GetParent(self.hwnd), WM_COMMAND, (GetDlgCtrlID(self.hwnd) as usize & 0xFFFF) | (what as usize) << 16, self.hwnd) };
    }

    fn changed(&self) {
        self.tell(EN_UPDATE);
        self.tell(EN_CHANGE);
    }

    /// The user did something: `kind` and `value` are those of the event.
    pub fn happened(&self, s: &Surface, kind: u32) {
        match (self.what, kind) {
            (What::Edit, 5) => {
                self.modified.set(true);
                self.changed();
            }
            (What::Push, 1) => self.tell(BN_CLICKED),
            (What::Check, 2) => self.click(s),
            _ => {}
        }
    }

    fn click(&self, s: &Surface) {
        if self.what == What::Check {
            // `BS_AUTOCHECKBOX` and `BS_AUTO3STATE` change by themselves; of the others, who hears the press takes care
            let now = self.checked.get();
            self.check(s, match self.style() & 0xF {
                3 => i32::from(now == 0),
                6 => (now + 1) % 3,
                _ => now,
            });
        }
        self.tell(BN_CLICKED);
    }

    fn check(&self, s: &Surface, state: i32) {
        self.checked.set(state);
        s.change(|c| tree(c).map(|t| t.set_int(self.component, CHECKED, state)));
    }

    fn text(&self, s: &Surface) -> String {
        if self.what != What::Edit {
            return self.caption.borrow().clone();
        }
        s.read(|c| c.ui().get::<TextField>(self.node).map(|f| f.value().to_owned())).flatten().unwrap_or_default()
    }

    fn put_text(&self, s: &Surface, text: &str) {
        if self.what == What::Edit {
            let style = self.style();
            s.change(|c| {
                if let Some(f) = field(c.ui(), self.node) {
                    f.set_case(if style & ES_UPPERCASE != 0 { Some(Case::Upper) } else { (style & ES_LOWERCASE != 0).then_some(Case::Lower) });
                    let most = self.limit.get();
                    // the limit is of what the user writes
                    f.set_max_length(None);
                    f.set_text("");
                    f.replace_selection(text);
                    f.set_max_length(Some(most));
                    f.select(0, 0);
                    f.forget_undo();
                }
            });
            self.modified.set(false);
            return;
        }
        s.change(|c| tree(c).map(|t| t.set_text(self.component, TEXT, &plain(text))));
        *self.caption.borrow_mut() = text.to_owned();
    }

    /// A key given to the field, whoever has the focus of the window.
    fn key(&self, s: &Surface, key: Key, ctrl: bool) {
        s.input(|c| c.ui().send(self.node, Event::Key(key, Mods { ctrl, ..Mods::default() })));
    }

    /// Changes the field and tells, when `f` answers that the text is another.
    fn edit(&self, s: &Surface, f: impl FnOnce(&mut TextField) -> bool) -> bool {
        let did = s.change(|c| field(c.ui(), self.node).is_some_and(f)).unwrap_or(false);
        if did {
            self.changed();
        }
        did
    }

    /// Numbers of a selection, in the units of the window.
    fn selection(&self, s: &Surface) -> (usize, usize) {
        let of = s.read(|c| c.ui().get::<TextField>(self.node).map(|f| (f.value().to_owned(), f.selection()))).flatten();
        of.map_or((0, 0), |(t, (a, b))| (kinds::units(&t, a), kinds::units(&t, b)))
    }

    fn read_only(&self) -> bool {
        self.style() & ES_READONLY != 0
    }

    /// Reads the text of a message, as long as its zero.
    ///
    /// # Safety
    /// `at` is null or a text of the sort of the window.
    unsafe fn given(&self, at: isize) -> String {
        if at == 0 {
            return String::new();
        }
        // SAFETY: by the contract.
        unsafe {
            if self.unicode() {
                let p = at as *const u16;
                let n = (0..).take_while(|i| p.add(*i).read_unaligned() != 0).count();
                String::from_utf16_lossy(&(0..n).map(|i| p.add(i).read_unaligned()).collect::<Vec<_>>())
            } else {
                let p = at as *const u8;
                let n = (0..).take_while(|i| *p.add(*i) != 0).count();
                ansi::read(std::slice::from_raw_parts(p, n))
            }
        }
    }

    /// Writes as much of a text as fits in `room`; answers how much, without a zero. `zero` puts one after it, in the room.
    ///
    /// # Safety
    /// `at` has that much room, of the sort of the window.
    unsafe fn write(&self, text: &str, at: isize, room: usize, zero: bool) -> isize {
        if at == 0 || room == 0 {
            return 0;
        }
        let most = room - usize::from(zero);
        // SAFETY: by the contract.
        unsafe {
            if self.unicode() {
                let units: Vec<u16> = text.encode_utf16().take(most).chain(zero.then_some(0)).collect();
                (at as *mut u8).copy_from_nonoverlapping(units.as_ptr().cast(), units.len() * 2);
                (units.len() - usize::from(zero)) as isize
            } else {
                let bytes: Vec<u8> = ansi::write(text).into_iter().take(most).chain(zero.then_some(0)).collect();
                (at as *mut u8).copy_from_nonoverlapping(bytes.as_ptr(), bytes.len());
                (bytes.len() - usize::from(zero)) as isize
            }
        }
    }

    fn length(&self, text: &str) -> usize {
        if self.unicode() { text.encode_utf16().count() } else { ansi::write(text).len() }
    }

    /// The character of a `WM_CHAR`; `None` while only its first half came.
    fn typed(&self, w: usize) -> Option<char> {
        let mut unit = w as u16;
        if !self.unicode() {
            let byte = w as u8;
            let bytes = match self.lead.take() {
                Some(first) => vec![first, byte],
                None if ansi::is_lead(byte) => {
                    self.lead.set(Some(byte));
                    return None;
                }
                None => vec![byte],
            };
            return ansi::read(&bytes).chars().next();
        }
        if (0xD800..0xDC00).contains(&unit) {
            self.high.set(Some(unit));
            return None;
        }
        let first = self.high.take().filter(|_| (0xDC00..0xE000).contains(&unit)).unwrap_or_else(|| std::mem::take(&mut unit));
        char::decode_utf16([first, unit].into_iter().take(if unit == 0 { 1 } else { 2 })).next()?.ok()
    }

    /// Something typed. The letters with Ctrl come here as the control of Windows has them, so that a program that looks at
    /// what is typed sees all of it.
    fn char(&self, s: &Surface, w: usize) {
        let Some(c) = self.typed(w) else { return };
        match c {
            '\u{1}' => self.key(s, Key::Letter('a'), true),
            '\u{3}' => self.key(s, Key::Letter('c'), true),
            '\u{8}' => self.key(s, Key::Backspace, false),
            '\u{16}' => self.key(s, Key::Letter('v'), true),
            '\u{18}' => self.key(s, Key::Letter('x'), true),
            '\u{1A}' => self.key(s, Key::Letter('z'), true),
            '\u{7F}' => self.key(s, Key::Backspace, true),
            c if c.is_control() || self.read_only() => {}
            c if self.style() & ES_NUMBER != 0 && !c.is_ascii_digit() => {}
            c => {
                let (a, b) = self.selection(s);
                if a == b && self.text(s).encode_utf16().count() >= self.limit.get() {
                    self.tell(EN_MAXTEXT);
                    return;
                }
                s.input(|x| x.ui().send(self.node, Event::Text(c)));
            }
        }
    }

    fn places(&self, s: &Surface) -> Option<AccessText> {
        s.read(|c| c.ui().access_text(self.node)).flatten()
    }

    /// # Safety
    /// The numbers are those of a message sent to the window.
    pub unsafe fn message(&self, s: &Surface, message: u32, w: usize, l: isize) -> Take {
        let answer = match message {
            WM_SETTEXT => {
                // SAFETY: the text of the message.
                let text = unsafe { self.given(l) };
                self.put_text(s, &text);
                if self.what == What::Edit {
                    self.changed();
                }
                1
            }
            // SAFETY: the room of the message.
            WM_GETTEXT => unsafe { self.write(&self.text(s), l, w, true) },
            WM_GETTEXTLENGTH => self.length(&self.text(s)) as isize,
            WM_SETFONT => {
                self.font.set(w);
                0
            }
            WM_GETFONT => self.font.get() as isize,
            WM_ENABLE => {
                s.change(|c| tree(c).map(|t| t.set_int(self.component, ENABLED, (w != 0).into())));
                return Take::Window;
            }
            // a toolkit may change the style of the window, and not send `BM_SETSTYLE`
            WM_STYLECHANGED if w as i32 == GWL_STYLE => {
                let (style, component) = (self.style(), self.component);
                s.change(|c| {
                    let Some(t) = tree(c) else { return };
                    // `WS_DISABLED`: `EnableWindow` says nothing after it
                    _ = t.set_int(component, ENABLED, (style & 0x0800_0000 == 0).into());
                    if self.what == What::Push {
                        _ = t.set_int(component, DEFAULT, (style & 0xF == 1).into());
                    }
                });
                return Take::Surface;
            }
            WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => {
                self.take_focus();
                return Take::Surface;
            }
            WM_GETDLGCODE => match self.what {
                _ if s.is_open() => return Take::Surface,
                // characters, arrows, and to have all of it selected when Tab brings the focus
                What::Edit => 0x89,
                What::Push => 0x2000 | if self.style() & 0xF == 1 { 0x10 } else { 0x20 },
                What::Check => 0x2000,
            },
            _ if self.what == What::Edit => return unsafe { self.edit_message(s, message, w, l) },
            BM_GETCHECK => self.checked.get() as isize,
            BM_SETCHECK => {
                let most = if matches!(self.style() & 0xF, 5 | 6) { 2 } else { 1 };
                if self.what == What::Check {
                    self.check(s, (w as i32).clamp(0, most));
                }
                0
            }
            // SAFETY: only asks.
            BM_GETSTATE => self.checked.get() as isize | if self.pushed.get() { 4 } else { 0 } | if unsafe { GetFocus() } == self.hwnd { 8 } else { 0 },
            BM_SETSTATE => {
                self.pushed.set(w != 0);
                0
            }
            BM_SETSTYLE => {
                self.set_style(self.style() & !0xFFFF | (w & 0xFFFF) as i32);
                if self.what == What::Push {
                    s.change(|c| tree(c).map(|t| t.set_int(self.component, DEFAULT, (w & 0xF == 1).into())));
                }
                0
            }
            BM_CLICK => {
                self.take_focus();
                self.click(s);
                0
            }
            _ => return Take::Surface,
        };
        Take::Answer(answer)
    }

    /// # Safety
    /// As [`Classic::message`].
    unsafe fn edit_message(&self, s: &Surface, message: u32, w: usize, l: isize) -> Take {
        let text = || self.text(s);
        let answer = match message {
            // the key comes again as a character
            WM_KEYDOWN if w == 8 => return Take::Window,
            // SAFETY: only asks.
            WM_KEYDOWN if matches!(w as u8, b'A' | b'C' | b'V' | b'X' | b'Z') && unsafe { GetKeyState(0x11) < 0 && GetKeyState(0x12) >= 0 } => return Take::Window,
            // with Insert and Delete, the older keys of the clipboard
            // SAFETY: only asks.
            WM_KEYDOWN if w == 0x2D => match unsafe { (GetKeyState(0x10) < 0, GetKeyState(0x11) < 0) } {
                (true, false) => return unsafe { self.edit_message(s, WM_PASTE, 0, 0) },
                (false, true) => return unsafe { self.edit_message(s, WM_COPY, 0, 0) },
                _ => return Take::Window,
            },
            // SAFETY: only asks.
            WM_KEYDOWN if w == 0x2E && unsafe { GetKeyState(0x10) < 0 } && self.selection(s).0 != self.selection(s).1 => return unsafe { self.edit_message(s, WM_CUT, 0, 0) },
            WM_CHAR => {
                self.char(s, w);
                0
            }
            WM_CUT | WM_COPY | WM_PASTE => {
                self.key(s, Key::Letter(match message {
                    WM_CUT => 'x',
                    WM_COPY => 'c',
                    _ => 'v',
                }), true);
                // `WM_COPY` answers whether there was something; the others say nothing
                1
            }
            WM_CLEAR => {
                if !self.read_only() && self.edit(s, |f| f.selection().0 != f.selection().1 && f.replace_selection("")) {
                    self.modified.set(true);
                }
                0
            }
            WM_UNDO | EM_UNDO => {
                if self.edit(s, TextField::undo) {
                    self.modified.set(true);
                }
                1
            }
            EM_CANUNDO => s.read(|c| c.ui().get::<TextField>(self.node).is_some_and(TextField::can_undo)).unwrap_or(false).into(),
            EM_EMPTYUNDOBUFFER => {
                s.change(|c| field(c.ui(), self.node).map(TextField::forget_undo));
                1
            }
            EM_GETSEL => {
                let (a, b) = self.selection(s);
                for (at, v) in [(w as *mut u32, a), (l as *mut u32, b)] {
                    if !at.is_null() {
                        // SAFETY: a number of the caller.
                        unsafe { at.write_unaligned(v as u32) };
                    }
                }
                if a > 0xFFFF || b > 0xFFFF { -1 } else { pair(a, b) }
            }
            EM_SETSEL => {
                let (from, to) = (w as u32 as i32, l as i32);
                s.change(|c| {
                    let Some(f) = field(c.ui(), self.node) else { return };
                    let at = |n: i32| usize::try_from(n).map_or(f.value().len(), |n| kinds::bytes(f.value(), n));
                    let (from, to) = if from < 0 { (f.selection().1, f.selection().1) } else { (at(from), at(to)) };
                    f.select(from.min(to), from.max(to));
                });
                1
            }
            EM_REPLACESEL => {
                // SAFETY: the text of the message.
                let new = unsafe { self.given(l) };
                let (a, b) = self.selection(s);
                if text().encode_utf16().count() - (b - a) + new.encode_utf16().count() > self.limit.get() {
                    self.tell(EN_MAXTEXT);
                }
                let did = self.edit(s, |f| {
                    let did = f.replace_selection(&new);
                    if w == 0 {
                        f.forget_undo();
                    }
                    did
                });
                if did {
                    self.modified.set(true);
                }
                1
            }
            EM_SCROLLCARET => 1,
            EM_GETMODIFY => self.modified.get().into(),
            EM_SETMODIFY => {
                self.modified.set(w != 0);
                1
            }
            EM_LIMITTEXT => {
                self.limit.set(if w == 0 { NO_LIMIT } else { w.min(NO_LIMIT) });
                let most = self.limit.get() as i32;
                s.change(|c| tree(c).map(|t| t.set_int(self.component, MAX_LENGTH, most)));
                1
            }
            EM_GETLIMITTEXT => self.limit.get() as isize,
            EM_SETREADONLY => {
                self.set_style(self.style() & !ES_READONLY | if w != 0 { ES_READONLY } else { 0 });
                s.change(|c| tree(c).map(|t| t.set_int(self.component, READ_ONLY, (w != 0).into())));
                1
            }
            EM_SETPASSWORDCHAR => {
                self.bullet.set(w);
                self.set_style(self.style() & !ES_PASSWORD | if w != 0 { ES_PASSWORD } else { 0 });
                s.change(|c| tree(c).map(|t| t.set_int(self.component, PASSWORD, (w != 0).into())));
                1
            }
            EM_GETPASSWORDCHAR => self.bullet.get() as isize,
            EM_GETLINECOUNT => 1,
            EM_LINEINDEX => if w as i32 <= 0 { 0 } else { -1 },
            EM_LINEFROMCHAR | EM_GETFIRSTVISIBLELINE => 0,
            EM_LINELENGTH => self.length(&text()) as isize,
            EM_GETLINE => {
                if w != 0 || l == 0 {
                    0
                } else {
                    // SAFETY: the room is in the first number of it; no zero is written after the text.
                    unsafe { self.write(&text(), l, (l as *const u16).read_unaligned().into(), false) }
                }
            }
            EM_POSFROMCHAR => {
                let text = text();
                let place = self.places(s).and_then(|p| {
                    let line = p.lines.first()?;
                    let n = text.char_indices().take_while(|(i, _)| *i < kinds::bytes(&text, w)).count();
                    (w < text.encode_utf16().count()).then(|| (*line.edges.get(n).unwrap_or(&line.rect[0]), line.rect[1]))
                });
                place.map_or(-1, |(x, y)| pair(x as usize, y as usize))
            }
            EM_CHARFROMPOS => {
                let (x, text) = (i32::from(l as i16), text());
                let n = self.places(s).and_then(|p| Some(p.lines.first()?.edges.iter().take_while(|e| **e <= x).count().saturating_sub(1))).unwrap_or(0);
                pair(text.chars().take(n).map(char::len_utf16).sum(), 0)
            }
            EM_SETCUEBANNER => {
                // this one is always of 16 bits
                // SAFETY: the text of the message.
                let hint = unsafe { crate::read_text(l as *const u16, -1) }.unwrap_or_default();
                s.change(|c| tree(c).map(|t| t.set_text(self.component, PLACEHOLDER, &hint)));
                1
            }
            EM_GETCUEBANNER => {
                let hint = s.read(|c| tree(c).and_then(|t| t.text(self.component, PLACEHOLDER).ok())).flatten().unwrap_or_default();
                // SAFETY: the room of the message.
                _ = unsafe { crate::write_text(&hint, w as *mut u16, l as i32) };
                (!hint.is_empty()).into()
            }
            _ => return Take::Surface,
        };
        Take::Answer(answer)
    }

    /// After the surface saw it.
    pub fn after(&self, message: u32) {
        match message {
            WM_SETFOCUS if self.what == What::Edit => self.tell(EN_SETFOCUS),
            WM_KILLFOCUS if self.what == What::Edit => self.tell(EN_KILLFOCUS),
            _ => {}
        }
    }

    /// The component it is over.
    pub fn component(&self) -> u32 {
        self.component
    }

    /// A check that a wrapper gave by a property, and not by a message, is the one that counts from here on.
    pub fn given_check(&self, state: i32) {
        self.checked.set(state);
    }
}

fn tree(c: &mut dyn Content) -> Option<&mut Tree> {
    (c as &mut dyn std::any::Any).downcast_mut::<Tree>()
}
