// SPDX-License-Identifier: MPL-2.0

//! `IAccessible`, for the systems and the clients without UI Automation: one
//! object for each node. An event names a node by a child id of the window's
//! object, and any object takes that id too, besides the places 1, 2, 3 of its
//! own children. The order of the methods is that of `oleacc.idl`.

use alloc::boxed::Box;
use alloc::format;
use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::Cell;
use core::ffi::c_void;
use core::ptr::null_mut;

use uui_core::{Access, AccessAction, Checked, Role};

use crate::com::*;
use crate::snap::{Key, Snap, empty};
use crate::uia::{View, is_field, order};
use crate::{Api, Shared};

/// `OBJID_CLIENT`.
pub const CLIENT_OBJECT: i32 = -4;

#[repr(C)]
struct Object {
    table: *const c_void,
    refs: Cell<u32>,
    shared: Rc<Shared>,
    api: Api,
    key: Option<Key>,
}

/// Makes an object with one reference.
pub fn object(shared: &Rc<Shared>, api: Api, key: Option<Key>) -> This {
    Box::into_raw(Box::new(Object { table: (&raw const TABLE).cast(), refs: Cell::new(1), shared: shared.clone(), api, key })).cast()
}

/// # Safety
/// `this` came from [`object`] and is still held.
unsafe fn get<'a>(this: This) -> &'a Object {
    // SAFETY: by the contract.
    unsafe { &*this.cast::<Object>() }
}

unsafe extern "system" fn query(this: This, id: *const Guid, out: *mut This) -> Hr {
    // SAFETY: a COM call: `this` is held by the caller, the others are valid.
    unsafe {
        let id = *id;
        answer(out, || match id {
            IID_UNKNOWN | IID_DISPATCH | IID_ACCESSIBLE => {
                add_ref(this);
                Ok(this)
            }
            IID_ENUM_VARIANT => {
                let o = get(this);
                let v = o.view()?;
                Ok(list(o, v.snap.children(v.at).map(|i| v.snap.entries[i].key).collect(), 0))
            }
            _ => Err(E_NOINTERFACE),
        })
    }
}

unsafe extern "system" fn add_ref(this: This) -> u32 {
    // SAFETY: a COM call.
    let o = unsafe { get(this) };
    o.refs.set(o.refs.get() + 1);
    o.refs.get()
}

unsafe extern "system" fn drop_ref(this: This) -> u32 {
    // SAFETY: a COM call; the last reference gives back the box of `object`.
    unsafe {
        let left = get(this).refs.get() - 1;
        get(this).refs.set(left);
        if left == 0 {
            drop(Box::from_raw(this.cast::<Object>()));
        }
        left
    }
}

impl Object {
    fn view(&self) -> Result<View, Hr> {
        let snap = self.shared.snap().ok_or(NOT_AVAILABLE)?;
        let at = snap.find(self.key).ok_or(NOT_AVAILABLE)?;
        Ok(View { snap, at })
    }

    /// The node a child id names. A caller that leaves it out means the object.
    fn child(&self, child: Variant) -> Result<View, Hr> {
        let mut v = self.view()?;
        let id = match child.as_int() {
            Some(id) => id,
            None if child.vt == VT_EMPTY => 0,
            None => return Err(E_INVALIDARG),
        };
        if id > 0 {
            v.at = match self.shared.key_of(id) {
                Some(key) => v.snap.find(Some(key)),
                None => v.snap.children(v.at).nth(id as usize - 1),
            }
            .ok_or(E_INVALIDARG)?;
        } else if id < 0 {
            return Err(E_INVALIDARG);
        }
        Ok(v)
    }

    fn make(&self, snap: &Snap, at: usize) -> Variant {
        Variant::pointer(VT_DISPATCH, object(&self.shared, self.api, snap.entries[at].key))
    }

    /// An error when there is no text, which is how these methods say it.
    fn text(&self, text: &str) -> Result<*mut u16, Hr> {
        if text.is_empty() { Err(S_FALSE) } else { Ok(self.api.aut.string(text)) }
    }

    fn act(&self, v: &View, action: AccessAction) -> Result<(), Hr> {
        let key = v.key.ok_or(DISP_E_MEMBERNOTFOUND)?;
        if v.access.disabled || !self.shared.act(key, action) {
            return Err(E_FAIL);
        }
        Ok(())
    }
}

/// `ROLE_SYSTEM_*`.
fn role(a: &Access) -> i32 {
    match a.role {
        Role::Alert => 0x08,
        Role::Window => 0x0A,
        Role::Menu => 0x0B,
        Role::MenuBar => 0x02,
        Role::MenuItem => 0x0C,
        Role::Tooltip => 0x0D,
        Role::Dialog => 0x12,
        Role::Group | Role::Navigation | Role::None => 0x14,
        Role::Separator => 0x15,
        Role::ToolBar => 0x16,
        Role::Status => 0x17,
        Role::Table | Role::Grid => 0x18,
        Role::ColumnHeader => 0x19,
        Role::Row => 0x1C,
        Role::Cell => 0x1D,
        Role::Link => 0x1E,
        Role::List => 0x21,
        Role::ListItem => 0x22,
        Role::Tree => 0x23,
        Role::TreeItem => 0x24,
        Role::Tab => 0x25,
        Role::TabPanel => 0x26,
        Role::Image => 0x28,
        Role::Text | Role::Heading => 0x29,
        Role::TextField | Role::SearchField => 0x2A,
        Role::Button => if a.popup.is_some() { 0x39 } else { 0x2B },
        Role::CheckBox | Role::Switch => 0x2C,
        Role::Radio => 0x2D,
        Role::ComboBox => 0x2E,
        Role::Progress => 0x30,
        Role::Slider => 0x33,
        Role::SpinButton => 0x34,
        Role::TabList => 0x3C,
    }
}

/// `STATE_SYSTEM_*`.
pub fn state(snap: &Snap, at: usize, active: bool) -> i32 {
    let a = &snap.entries[at].access;
    let fixed = a.read_only || a.role == Role::Progress || (is_field(a.role) && a.disabled);
    let marks = [
        (a.disabled, 0x1),
        (snap.is_selected(at), 0x2),
        (active && snap.focus() == Some(at), 0x4),
        (a.role == Role::Button && a.checked == Some(Checked::On), 0x8),
        (a.checked == Some(Checked::On) && a.role != Role::Button, 0x10),
        (a.checked == Some(Checked::Mixed), 0x20),
        (fixed, 0x40),
        (snap.expands(at) == Some(true), 0x200),
        (snap.expands(at) == Some(false), 0x400),
        (a.role == Role::Progress && a.range.is_none(), 0x800),
        (at != 0 && empty(snap.visible(at)), 0x1_0000),
        (at == 0 || snap.focusable(at), 0x10_0000),
        (snap.is_selectable(at), 0x20_0000),
        (a.role == Role::Link, 0x40_0000),
        (a.multiselect, 0x100_0000),
        (a.password, 0x2000_0000),
        (a.popup.is_some(), 0x4000_0000),
    ];
    marks.iter().filter(|m| m.0).fold(0, |all, m| all | m.1)
}

/// What the interface has no place for: the reason of an error, the position,
/// the order of a column.
fn description(v: &View) -> String {
    let a = &v.access;
    let place = v.snap.position(v.at).map_or(String::new(), |(at, of)| format!("{at} / {of}"));
    let parts = [&*a.description, order(a.sorted), &*place];
    parts.into_iter().filter(|p| !p.is_empty()).collect::<Vec<_>>().join(", ")
}

/// The verb of the default action; empty when there is none.
fn verb(a: &Access) -> &'static str {
    match a.role {
        // what it does is to choose it, also when it has a menu
        Role::Tab => "Switch",
        _ if a.expanded.is_some() || a.popup.is_some() => if a.expanded == Some(true) { "Close" } else { "Open" },
        Role::CheckBox | Role::Switch | Role::Radio => if a.checked == Some(Checked::On) && a.role != Role::Radio { "Uncheck" } else { "Check" },
        Role::Button | Role::ColumnHeader => "Press",
        Role::MenuItem => "Execute",
        Role::Link => "Jump",
        Role::ListItem | Role::Row | Role::Cell | Role::TreeItem if a.selected.is_some() => "Select",
        _ => "",
    }
}

macro_rules! methods {
    ($($name:ident($o:ident $(, $arg:ident: $t:ty)*) -> $out:ty $body:block)*) => {$(
        unsafe extern "system" fn $name(this: This $(, $arg: $t)*, out: *mut $out) -> Hr {
            // SAFETY: a COM call: `this` is an object held by the caller, and
            // `out` is its place for the answer. In `parent`, the window is ours.
            unsafe {
                let $o = get(this);
                answer(out, || $body)
            }
        }
    )*};
}

methods! {
    type_count(_o) -> u32 { Ok(1) }
    parent(o) -> This {
        let v = o.view()?;
        if v.at != 0 {
            return Ok(object(&o.shared, o.api, v.snap.entries[v.parent].key));
        }
        // the parent of the client area is the window, which the system makes
        let mut out = null_mut();
        let acc = o.api.acc.ok_or(S_FALSE)?;
        let hr = (acc.from_window)(o.shared.window, 0, &IID_DISPATCH, &mut out);
        if hr < 0 { Err(hr) } else { Ok(out) }
    }
    child_count(o) -> i32 { let v = o.view()?; Ok(v.snap.children(v.at).count() as i32) }
    child(o, child: Variant) -> This { let v = o.child(child)?; Ok(object(&o.shared, o.api, v.key)) }
    name(o, child: Variant) -> *mut u16 { let v = o.child(child)?; o.text(&v.access.name) }
    value(o, child: Variant) -> *mut u16 {
        let v = o.child(child)?;
        let a = &v.access;
        if a.password {
            return Err(E_ACCESSDENIED);
        }
        match (&a.value, a.range, a.level) {
            (Some(value), _, _) => Ok(o.api.aut.string(value)),
            (None, Some((now, _, _)), _) => o.text(&format!("{now}")),
            // of a tree item, the value is the level, from 0
            (None, None, Some(level)) if a.role == Role::TreeItem => o.text(&format!("{}", level.saturating_sub(1))),
            _ => Err(DISP_E_MEMBERNOTFOUND),
        }
    }
    describe(o, child: Variant) -> *mut u16 { o.text(&description(&o.child(child)?)) }
    role_of(o, child: Variant) -> Variant { Ok(Variant::int(role(&o.child(child)?.access))) }
    state_of(o, child: Variant) -> Variant {
        let v = o.child(child)?;
        Ok(Variant::int(state(&v.snap, v.at, o.shared.host().is_some_and(|h| h.active()))))
    }
    help(o, child: Variant) -> *mut u16 { o.text(&o.child(child)?.access.placeholder) }
    shortcut(o, child: Variant) -> *mut u16 { o.text(&o.child(child)?.access.shortcut) }
    focus(o) -> Variant {
        let v = o.view()?;
        Ok(match v.snap.focus().filter(|f| v.snap.inside(*f, v.at)) {
            Some(f) if f == v.at => Variant::int(0),
            Some(f) => o.make(&v.snap, f),
            None => Variant::EMPTY,
        })
    }
    selection(o) -> Variant {
        let v = o.view()?;
        let all: Vec<usize> = v.snap.chosen(v.at);
        Ok(match all[..] {
            [] => Variant::EMPTY,
            [one] => o.make(&v.snap, one),
            _ => Variant::pointer(VT_UNKNOWN, list(o, all.iter().map(|i| v.snap.entries[*i].key).collect(), 0)),
        })
    }
    default_action(o, child: Variant) -> *mut u16 { o.text(verb(&o.child(child)?.access)) }
    navigate(o, way: i32, from: Variant) -> Variant {
        let v = o.child(from)?;
        let to = match way {
            5 => v.snap.sibling(v.at, false),
            6 => v.snap.sibling(v.at, true),
            7 => v.snap.children(v.at).next(),
            8 => v.snap.children(v.at).next_back(),
            _ => None,
        };
        Ok(o.make(&v.snap, to.ok_or(S_FALSE)?))
    }
}

unsafe extern "system" fn hit_test(this: This, x: i32, y: i32, out: *mut Variant) -> Hr {
    // SAFETY: a COM call.
    unsafe {
        let o = get(this);
        answer(out, || {
            let v = o.view()?;
            let (x, y) = o.shared.host().ok_or(NOT_AVAILABLE)?.to_client(x, y);
            let r = v.rect;
            if x < r[0] || x >= r[2] || y < r[1] || y >= r[3] {
                return Err(S_FALSE);
            }
            let at = v.snap.at_point(x, y);
            Ok(if at == v.at || !v.snap.inside(at, v.at) { Variant::int(0) } else { o.make(&v.snap, at) })
        })
    }
}

unsafe extern "system" fn type_info(this: This, index: u32, _language: u32, out: *mut This) -> Hr {
    // SAFETY: a COM call.
    unsafe {
        let o = get(this);
        answer(out, || if index == 0 { o.api.aut.accessible_type().ok_or(E_NOTIMPL) } else { Err(E_INVALIDARG) })
    }
}

unsafe extern "system" fn names(this: This, _id: *const Guid, wanted: *const *const u16, count: u32, _language: u32, out: *mut i32) -> Hr {
    // SAFETY: a COM call; the parameters go on as they came.
    unsafe {
        let aut = get(this).api.aut;
        let Some(info) = aut.accessible_type() else { return E_NOTIMPL };
        let hr = (aut.names)(info, wanted, count, out);
        release(info);
        hr
    }
}

#[allow(clippy::too_many_arguments)]
unsafe extern "system" fn invoke(this: This, member: i32, _id: *const Guid, _language: u32, flags: u16, args: *mut c_void, out: *mut Variant, error: *mut c_void, bad: *mut u32) -> Hr {
    // SAFETY: as above; the type is that of this object's table.
    unsafe {
        let aut = get(this).api.aut;
        let Some(info) = aut.accessible_type() else { return E_NOTIMPL };
        let hr = (aut.invoke)(this, info, member, flags, args, out, error, bad);
        release(info);
        hr
    }
}

unsafe extern "system" fn help_topic(_this: This, file: *mut *mut u16, _child: Variant, topic: *mut i32) -> Hr {
    // SAFETY: a COM call; both places are the caller's.
    unsafe {
        if !topic.is_null() {
            *topic = 0;
        }
        answer(file, || Err(DISP_E_MEMBERNOTFOUND))
    }
}

unsafe extern "system" fn select(this: This, flags: i32, child: Variant) -> Hr {
    // SAFETY: a COM call.
    let o = unsafe { get(this) };
    let done = (|| {
        let v = o.child(child)?;
        // extending, adding and removing are not something a component can be
        // asked for yet
        if flags & !0x3 != 0 || flags == 0 {
            return Err(E_INVALIDARG);
        }
        if flags & 1 != 0 {
            o.act(&v, AccessAction::Focus)?;
        }
        if flags & 2 != 0 {
            if !v.snap.is_selectable(v.at) {
                return Err(E_INVALIDARG);
            }
            // the focus may have chosen it, and pressing a chosen branch folds it
            let snap = o.shared.snap().ok_or(NOT_AVAILABLE)?;
            if !snap.find(v.key).is_some_and(|at| snap.is_settled(at)) {
                o.act(&v, AccessAction::Activate)?;
            }
        }
        Ok(())
    })();
    done.err().unwrap_or(S_OK)
}

unsafe extern "system" fn location(this: This, x: *mut i32, y: *mut i32, w: *mut i32, h: *mut i32, child: Variant) -> Hr {
    // SAFETY: a COM call; the places are the caller's.
    unsafe {
        let o = get(this);
        if x.is_null() || y.is_null() || w.is_null() || h.is_null() {
            return E_POINTER;
        }
        (*x, *y, *w, *h) = (0, 0, 0, 0);
        let v = match o.child(child) {
            Ok(v) => v,
            Err(e) => return e,
        };
        let Some(host) = o.shared.host() else { return NOT_AVAILABLE };
        let r = host.to_screen(v.snap.place(v.at));
        (*x, *y, *w, *h) = (r[0], r[1], r[2] - r[0], r[3] - r[1]);
        S_OK
    }
}

unsafe extern "system" fn do_default_action(this: This, child: Variant) -> Hr {
    // SAFETY: a COM call.
    let o = unsafe { get(this) };
    let done = o.child(child).and_then(|v| match v.access.expanded {
        _ if verb(&v.access).is_empty() => Err(DISP_E_MEMBERNOTFOUND),
        // what the verb says; pressing opens what has no other way
        Some(open) => o.act(&v, if open { AccessAction::Collapse } else { AccessAction::Expand }).or_else(|_| o.act(&v, AccessAction::Activate)),
        None => o.act(&v, AccessAction::Activate),
    });
    done.err().unwrap_or(S_OK)
}

unsafe extern "system" fn put_name(_this: This, _child: Variant, _name: *mut u16) -> Hr {
    DISP_E_MEMBERNOTFOUND
}

unsafe extern "system" fn put_value(this: This, child: Variant, text: *mut u16) -> Hr {
    // SAFETY: a COM call; the string is valid.
    let (o, text) = unsafe { (get(this), get(this).api.aut.read(text)) };
    let done = (|| {
        let v = o.child(child)?;
        if v.access.disabled || v.access.read_only {
            return Err(E_FAIL);
        }
        if let Some((_, least, most)) = v.access.range {
            let to = text.trim().trim_end_matches('%').parse().ok().filter(|n| (least..=most).contains(n)).ok_or(E_INVALIDARG)?;
            return o.act(&v, AccessAction::SetValue(to));
        }
        let Some((id, None)) = v.key else { return Err(DISP_E_MEMBERNOTFOUND) };
        if o.shared.write(id, &text) { Ok(()) } else { Err(DISP_E_MEMBERNOTFOUND) }
    })();
    done.err().unwrap_or(S_OK)
}

static TABLE: Table<28> = Table([
    query as *const c_void,
    add_ref as *const c_void,
    drop_ref as *const c_void,
    type_count as *const c_void,
    type_info as *const c_void,
    names as *const c_void,
    invoke as *const c_void,
    parent as *const c_void,
    child_count as *const c_void,
    child as *const c_void,
    name as *const c_void,
    value as *const c_void,
    describe as *const c_void,
    role_of as *const c_void,
    state_of as *const c_void,
    help as *const c_void,
    help_topic as *const c_void,
    shortcut as *const c_void,
    focus as *const c_void,
    selection as *const c_void,
    default_action as *const c_void,
    select as *const c_void,
    location as *const c_void,
    navigate as *const c_void,
    hit_test as *const c_void,
    do_default_action as *const c_void,
    put_name as *const c_void,
    put_value as *const c_void,
]);

// ----- IEnumVARIANT: the children of an object, or the chosen ones -----

#[repr(C)]
struct List {
    table: *const c_void,
    refs: Cell<u32>,
    shared: Rc<Shared>,
    api: Api,
    keys: Vec<Option<Key>>,
    at: Cell<usize>,
}

fn list(o: &Object, keys: Vec<Option<Key>>, at: usize) -> This {
    Box::into_raw(Box::new(List { table: (&raw const LIST).cast(), refs: Cell::new(1), shared: o.shared.clone(), api: o.api, keys, at: Cell::new(at) })).cast()
}

/// # Safety
/// `this` came from [`list`] and is still held.
unsafe fn items<'a>(this: This) -> &'a List {
    // SAFETY: by the contract.
    unsafe { &*this.cast::<List>() }
}

unsafe extern "system" fn list_query(this: This, id: *const Guid, out: *mut This) -> Hr {
    // SAFETY: a COM call.
    unsafe {
        let id = *id;
        answer(out, || {
            if id != IID_UNKNOWN && id != IID_ENUM_VARIANT {
                return Err(E_NOINTERFACE);
            }
            list_add_ref(this);
            Ok(this)
        })
    }
}

unsafe extern "system" fn list_add_ref(this: This) -> u32 {
    // SAFETY: a COM call.
    let l = unsafe { items(this) };
    l.refs.set(l.refs.get() + 1);
    l.refs.get()
}

unsafe extern "system" fn list_drop_ref(this: This) -> u32 {
    // SAFETY: a COM call; the last reference gives back the box of `list`.
    unsafe {
        let left = items(this).refs.get() - 1;
        items(this).refs.set(left);
        if left == 0 {
            drop(Box::from_raw(this.cast::<List>()));
        }
        left
    }
}

unsafe extern "system" fn list_next(this: This, count: u32, out: *mut Variant, got: *mut u32) -> Hr {
    // SAFETY: a COM call: `out` has room for `count` variants.
    unsafe {
        let l = items(this);
        if out.is_null() {
            return E_POINTER;
        }
        let from = l.at.get();
        let n = (count as usize).min(l.keys.len() - from);
        for i in 0..n {
            out.add(i).write(Variant::pointer(VT_DISPATCH, object(&l.shared, l.api, l.keys[from + i])));
        }
        l.at.set(from + n);
        if !got.is_null() {
            *got = n as u32;
        }
        if n == count as usize { S_OK } else { S_FALSE }
    }
}

unsafe extern "system" fn list_skip(this: This, count: u32) -> Hr {
    // SAFETY: a COM call.
    let l = unsafe { items(this) };
    let to = l.at.get().saturating_add(count as usize);
    l.at.set(to.min(l.keys.len()));
    if to <= l.keys.len() { S_OK } else { S_FALSE }
}

unsafe extern "system" fn list_reset(this: This) -> Hr {
    // SAFETY: a COM call.
    unsafe { items(this) }.at.set(0);
    S_OK
}

unsafe extern "system" fn list_clone(this: This, out: *mut This) -> Hr {
    // SAFETY: a COM call.
    unsafe {
        let l = items(this);
        answer(out, || {
            let copy = List { table: l.table, refs: Cell::new(1), shared: l.shared.clone(), api: l.api, keys: l.keys.clone(), at: l.at.clone() };
            Ok(Box::into_raw(Box::new(copy)).cast())
        })
    }
}

static LIST: Table<7> = Table([
    list_query as *const c_void,
    list_add_ref as *const c_void,
    list_drop_ref as *const c_void,
    list_next as *const c_void,
    list_skip as *const c_void,
    list_reset as *const c_void,
    list_clone as *const c_void,
]);
