// SPDX-License-Identifier: MPL-2.0

//! Accessibility of a `universal-ui` window on Windows.
//!
//! The library paints everything in one window, so the system sees nothing in
//! it. [`Bridge`] answers `WM_GETOBJECT` with the tree of [`uui_core::Ui::access`]:
//! by UI Automation where the system has it (Windows 7 on, and XP with the
//! update), and by `IAccessible` (MSAA) before that. Both are found at run
//! time, when the first client asks, so a program that uses this crate starts
//! on a system without them and pays nothing while nobody asks.
//!
//! **How a host uses it.** Implement [`Host`]; send every `WM_GETOBJECT` to
//! [`Bridge::get_object`]; call [`Bridge::update`] after each input or tick,
//! with nothing of the `Ui` borrowed, since a client may call back during it;
//! after the first `WM_GETOBJECT` too, by a message posted then, to tell where
//! the focus is; call [`Bridge::close`] in `WM_DESTROY`. All in the thread of the window,
//! where the clients' calls arrive too, as messages: that thread is in a
//! single-threaded apartment of COM, or in none yet. In another kind of
//! apartment the calls would come in other threads, and nothing is answered.

#![cfg(windows)]
#![no_std]
#![warn(missing_docs)]

extern crate alloc;

mod com;
mod events;
mod msaa;
mod range;
mod snap;
mod text;
mod uia;

use alloc::collections::BTreeMap;
use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::{Cell, OnceCell, RefCell};

use uui_core::{AccessAction, AccessNode, AccessText, NodeId, Rect, Role};

use com::{Ole, OleAcc, OleAut, UiaCore, User};
use snap::{Key, Snap};

/// What a client asks of a window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowAction {
    /// Close it.
    Close,
    /// Fill the screen.
    Maximize,
    /// Back to its size.
    Restore,
    /// To the task bar.
    Minimize,
}

/// The window and its `Ui`, as the bridge sees them.
///
/// The methods take `&self` because clients call at any moment the thread waits
/// for messages, also inside [`Bridge::update`]. Nothing is painted or told to
/// anybody inside them: a host notes what changed, and does it when the message
/// it posts to itself arrives.
pub trait Host {
    /// [`uui_core::Ui::access`]; `None` when it cannot be read now.
    fn nodes(&self) -> Option<Vec<AccessNode>>;
    /// Size of the client area, in pixels.
    fn size(&self) -> (i32, i32);
    /// [`uui_core::Ui::access_do`].
    fn act(&self, id: NodeId, item: Option<usize>, action: AccessAction) -> bool;
    /// [`uui_core::Ui::access_text`].
    fn text(&self, id: NodeId) -> Option<AccessText>;
    /// [`uui_core::Ui::access_write`].
    fn write(&self, id: NodeId, text: &str) -> bool;
    /// A rectangle of the client area, in the screen.
    fn to_screen(&self, r: Rect) -> Rect;
    /// A point of the screen, in the client area.
    fn to_client(&self, x: i32, y: i32) -> (i32, i32);
    /// The window has the keyboard.
    fn active(&self) -> bool;
    /// Does something to the window (`None`) or to a dialog in it; false when it
    /// cannot. The visual states are only asked of the window.
    fn window(&self, dialog: Option<NodeId>, action: WindowAction) -> bool {
        let _ = (dialog, action);
        false
    }
    /// False for a control inside a window of somebody else: it has no title and
    /// nobody closes it.
    fn is_window(&self) -> bool {
        true
    }
    /// How a role with no control type of its own is called, in the language
    /// of the app. The system names the others in its language.
    fn role_name(&self, role: Role) -> Option<String> {
        Some(String::from(match role {
            Role::Switch => "toggle switch",
            Role::SearchField => "search box",
            Role::Dialog => "dialog",
            Role::Alert => "alert",
            _ => return None,
        }))
    }
}

/// Which interface answers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    /// UI Automation, or MSAA where there is none.
    #[default]
    Auto,
    /// MSAA always, to test it on a new system.
    Msaa,
}

/// Functions of the system, loaded when the first client asks.
#[derive(Clone, Copy)]
struct Api {
    aut: OleAut,
    uia: Option<UiaCore>,
    acc: Option<OleAcc>,
}

/// What every object given to a client shares.
struct Shared {
    window: isize,
    mode: Mode,
    /// `None` after the window is gone: the objects still held answer that
    /// they are not available.
    host: RefCell<Option<Rc<dyn Host>>>,
    api: OnceCell<Option<Api>>,
    user: OnceCell<Option<User>>,
    /// The tree since the last change.
    now: RefCell<Option<Rc<Snap>>>,
    /// Child ids of MSAA, which only grow.
    ids: RefCell<Ids>,
}

#[derive(Default)]
struct Ids {
    of: BTreeMap<(u64, Option<usize>), i32>,
    keys: Vec<Key>,
}

/// Where the child ids of MSAA start. Below it they are places among the
/// children, from 1, as every client may try.
const FIRST_ID: i32 = 0x10000;

impl Shared {
    fn host(&self) -> Option<Rc<dyn Host>> {
        self.host.borrow().clone()
    }

    fn api(&self) -> Option<Api> {
        *self.api.get_or_init(|| {
            let ole = Ole::load()?;
            // it fails in a multithreaded apartment, where the calls of the
            // clients would come in other threads
            // SAFETY: the argument is reserved.
            if unsafe { (ole.initialize)(core::ptr::null_mut()) } < 0 {
                return None;
            }
            let aut = OleAut::load()?;
            let uia = if self.mode == Mode::Msaa { None } else { UiaCore::load() };
            let acc = if uia.is_none() { OleAcc::load() } else { None };
            Some(Api { aut, uia, acc })
        })
    }

    /// The functions, once a client asked.
    fn loaded(&self) -> Option<Api> {
        self.api.get().copied().flatten()
    }

    fn user(&self) -> Option<User> {
        *self.user.get_or_init(User::load)
    }

    fn snap(&self) -> Option<Rc<Snap>> {
        if let Some(snap) = self.now.borrow().as_ref() {
            return Some(snap.clone());
        }
        let host = self.host()?;
        let snap = Rc::new(Snap::new(host.nodes()?, host.size(), self.loaded().is_some_and(|a| a.uia.is_some()), host.is_window()));
        *self.now.borrow_mut() = Some(snap.clone());
        Some(snap)
    }

    /// Does something and forgets the tree, which may have changed.
    fn act(&self, key: Key, action: AccessAction) -> bool {
        let done = self.host().is_some_and(|h| h.act(key.0, key.1, action));
        self.now.take();
        done
    }

    fn write(&self, id: NodeId, text: &str) -> bool {
        let done = self.host().is_some_and(|h| h.write(id, text));
        self.now.take();
        done
    }

    fn child_id(&self, key: Key) -> i32 {
        let ids = &mut *self.ids.borrow_mut();
        *ids.of.entry((snap::number(key.0), key.1)).or_insert_with(|| {
            ids.keys.push(key);
            FIRST_ID + ids.keys.len() as i32 - 1
        })
    }

    fn key_of(&self, id: i32) -> Option<Key> {
        self.ids.borrow().keys.get(usize::try_from(id - FIRST_ID).ok()?).copied()
    }
}

/// The accessibility of one window.
pub struct Bridge {
    shared: Rc<Shared>,
    /// What the clients were last told.
    told: RefCell<Option<events::Told>>,
    /// A client's call during an event may lead here again.
    telling: Cell<bool>,
    /// It did: there may be more to tell.
    again: Cell<bool>,
}

impl Bridge {
    /// The bridge of a window, given its handle. Loads nothing yet. The thread of
    /// the window cannot be in a multithreaded apartment.
    pub fn new(window: isize, host: Rc<dyn Host>, mode: Mode) -> Bridge {
        let shared = Shared {
            window,
            mode,
            host: RefCell::new(Some(host)),
            api: OnceCell::new(),
            user: OnceCell::new(),
            now: RefCell::new(None),
            ids: RefCell::default(),
        };
        Bridge { shared: Rc::new(shared), told: RefCell::new(None), telling: Cell::new(false), again: Cell::new(false) }
    }

    /// Answers `WM_GETOBJECT`; `None` leaves it to `DefWindowProc`.
    pub fn get_object(&self, wparam: usize, lparam: isize) -> Option<isize> {
        // only the low 32 bits count, in 64-bit systems too. The positive ones
        // are those UI Automation gives in the events it makes for MSAA clients:
        // asked with the client area or with them, it answers as MSAA (measured)
        let what = lparam as i32;
        if what != uia::ROOT_OBJECT && what != msaa::CLIENT_OBJECT && what <= 0 {
            return None;
        }
        self.shared.host()?;
        let api = self.shared.api()?;
        if self.told.borrow().is_none() {
            // what changes from here on is told to this client, and first where
            // the focus is: NVDA, which finds it by itself in a new window, then
            // has it as an MSAA object and misses its changes (measured)
            let told = events::read(&self.shared).map(events::Told::without_focus);
            *self.told.borrow_mut() = told;
        }
        if let Some(core) = api.uia {
            let root = uia::element(&self.shared, api, None);
            // SAFETY: the parameters of the message and an object of ours, whose
            // reference is given back after the call.
            unsafe {
                let answer = (core.return_provider)(self.shared.window, wparam, lparam, root);
                com::release(root);
                Some(answer)
            }
        } else {
            let acc = api.acc.filter(|_| what == msaa::CLIENT_OBJECT)?;
            let root = msaa::object(&self.shared, api, None);
            // SAFETY: as above.
            unsafe {
                let answer = (acc.from_object)(&com::IID_ACCESSIBLE, wparam, root);
                com::release(root);
                Some(answer)
            }
        }
    }

    /// Tells the clients what changed since the last call. Cheap while there
    /// are none.
    pub fn update(&self) {
        self.shared.now.take();
        if self.telling.replace(true) {
            self.again.set(true);
            return;
        }
        loop {
            events::tell(&self.shared, &self.told);
            if !self.again.take() {
                break;
            }
            self.shared.now.take();
        }
        self.telling.set(false);
    }

    /// The window is being destroyed. Objects still held by clients stay valid
    /// and answer that they are not available.
    pub fn close(&self) {
        self.shared.host.take();
        self.shared.now.take();
        if let Some(core) = self.shared.loaded().and_then(|a| a.uia) {
            // SAFETY: the documented call for a window that is going away.
            unsafe { (core.return_provider)(self.shared.window, 0, 0, core::ptr::null_mut()) };
        }
    }
}

impl Drop for Bridge {
    fn drop(&mut self) {
        self.shared.host.take();
    }
}
