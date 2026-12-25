// SPDX-License-Identifier: MPL-2.0

//! `ITextRangeProvider`: two positions in the text of a field.

use alloc::boxed::Box;
use alloc::vec::Vec;
use core::cell::Cell;
use core::ffi::c_void;
use core::ptr::null_mut;

use uui_core::AccessAction;

use crate::com::*;
use crate::snap::{cut, empty};
use crate::text::{Doc, Unit};
use crate::uia::Element;

const IID_RANGE: Guid = Guid::new(0x5347ad7b_c355_46f8_aff5_909033582f63);

#[repr(C)]
struct Range {
    table: *const c_void,
    refs: Cell<u32>,
    /// The field, with a reference of ours.
    field: This,
    start: Cell<usize>,
    end: Cell<usize>,
}

/// Makes a range; takes the reference to the field.
pub fn range(field: This, start: usize, end: usize) -> This {
    Box::into_raw(Box::new(Range { table: (&raw const TABLE).cast(), refs: Cell::new(1), field, start: Cell::new(start), end: Cell::new(end) })).cast()
}

impl Drop for Range {
    fn drop(&mut self) {
        // SAFETY: the reference taken in `range`.
        unsafe { release(self.field) };
    }
}

/// # Safety
/// `this` came from [`range`] and is still held.
unsafe fn get<'a>(this: This) -> &'a Range {
    // SAFETY: by the contract.
    unsafe { &*this.cast::<Range>() }
}

unsafe extern "system" fn query(this: This, id: *const Guid, out: *mut This) -> Hr {
    // SAFETY: a COM call: `this` is held by the caller, the others are valid.
    unsafe {
        let id = *id;
        answer(out, || {
            if id != IID_UNKNOWN && id != IID_RANGE {
                return Err(E_NOINTERFACE);
            }
            add_ref(this);
            Ok(this)
        })
    }
}

unsafe extern "system" fn add_ref(this: This) -> u32 {
    // SAFETY: a COM call.
    let r = unsafe { get(this) };
    r.refs.set(r.refs.get() + 1);
    r.refs.get()
}

unsafe extern "system" fn drop_ref(this: This) -> u32 {
    // SAFETY: a COM call; the last reference gives back the box of `range`.
    unsafe {
        let left = get(this).refs.get() - 1;
        get(this).refs.set(left);
        if left == 0 {
            drop(Box::from_raw(this.cast::<Range>()));
        }
        left
    }
}

impl Range {
    fn field(&self) -> &Element {
        // SAFETY: made by `uia::element`, whose first interface is the first
        // field, and held until the range goes.
        unsafe { &*self.field.cast::<Element>() }
    }

    /// The text as it is now, and the two positions in it.
    fn now(&self) -> Result<(Doc, usize, usize), Hr> {
        let doc = self.field().doc()?;
        let (a, b) = (doc.snap(self.start.get()), doc.snap(self.end.get()));
        Ok((doc, a, b))
    }

    fn set(&self, start: usize, end: usize) {
        self.start.set(start);
        self.end.set(end);
    }

    fn with(&self, start: usize, end: usize) -> This {
        // SAFETY: an object we hold; the new range takes the new reference.
        unsafe { reference(self.field) };
        range(self.field, start, end)
    }

    fn end_of(&self, which: i32) -> Result<&Cell<usize>, Hr> {
        match which {
            0 => Ok(&self.start),
            1 => Ok(&self.end),
            _ => Err(E_INVALIDARG),
        }
    }

    /// Moves one end; the other goes along when they would cross.
    fn put(&self, which: i32, at: usize) {
        if which == 0 {
            self.set(at, self.end.get().max(at));
        } else {
            self.set(self.start.get().min(at), at);
        }
    }

    fn attribute(&self, id: i32) -> Result<Option<Variant>, Hr> {
        let v = self.field().view()?;
        Ok(match id {
            // hidden, read only, active
            40013 => Some(Variant::bool(false)),
            40015 => Some(Variant::bool(self.field().read_only(&v))),
            40036 => Some(Variant::bool(v.focused)),
            // the end of the selection where the caret is
            40037 => {
                let (doc, _, _) = self.now()?;
                let (a, c) = (doc.access.anchor, doc.access.caret);
                Some(Variant::int(if a == c { 0 } else if c < a { 1 } else { 2 }))
            }
            FLOW => {
                let (doc, a, b) = self.now()?;
                match doc.flow((a, b)) {
                    // from right to left, or as usual
                    Some(Some(rtl)) => Some(Variant::int(rtl.into())),
                    Some(None) => self.field().api.uia.map(|core| reserved(core.mixed)),
                    None => None,
                }
            }
            _ => None,
        })
    }
}

/// `UIA_TextFlowDirectionsAttributeId`: the only one that is not the same in the whole text.
const FLOW: i32 = 40028;

/// One of the values of the system that say why there is none.
fn reserved(get: unsafe extern "system" fn(*mut This) -> Hr) -> Variant {
    let mut value = null_mut();
    // SAFETY: writes one pointer, with a reference that goes with the answer.
    unsafe { get(&mut value) };
    Variant::pointer(VT_UNKNOWN, value)
}

/// # Safety
/// `p` is a valid COM pointer.
unsafe fn reference(p: This) {
    // SAFETY: by the contract; `AddRef` is the second method of any object.
    unsafe {
        let f = core::mem::transmute::<*const c_void, unsafe extern "system" fn(This) -> u32>(*(*p).cast::<*const c_void>().add(1));
        f(p);
    }
}

/// Another range of the client. In the same thread and apartment it is always
/// one of ours: a client cannot make them.
///
/// # Safety
/// `p` is null or a range given by this window.
unsafe fn other<'a>(p: This) -> Result<&'a Range, Hr> {
    // SAFETY: the table tells a range of ours from anything else.
    unsafe { if !p.is_null() && *p == (&raw const TABLE).cast::<c_void>() { Ok(get(p)) } else { Err(E_INVALIDARG) } }
}

macro_rules! methods {
    ($($name:ident($r:ident $(, $arg:ident: $t:ty)*) -> $out:ty $body:block)*) => {$(
        unsafe extern "system" fn $name(this: This $(, $arg: $t)*, out: *mut $out) -> Hr {
            // SAFETY: a COM call: `this` is a range held by the caller, `out` is
            // its place for the answer, and the ranges and strings given are valid.
            #[allow(unused_unsafe)]
            unsafe {
                let $r = get(this);
                answer(out, || $body)
            }
        }
    )*};
}

macro_rules! actions {
    ($($name:ident($r:ident $(, $arg:ident: $t:ty)*) $body:block)*) => {$(
        unsafe extern "system" fn $name(this: This $(, $arg: $t)*) -> Hr {
            // SAFETY: as above.
            let $r = unsafe { get(this) };
            attempt(|| $body)
        }
    )*};
}

methods! {
    clone(r) -> This { Ok(r.with(r.start.get(), r.end.get())) }
    compare(r, to: This) -> i32 {
        // a range of another field is only different
        let Ok(to) = other(to) else { return Ok(0) };
        Ok((r.field().key == to.field().key && r.start == to.start && r.end == to.end).into())
    }
    compare_ends(r, which: i32, to: This, target: i32) -> i32 {
        let to = other(to)?;
        if r.field().key != to.field().key {
            return Err(E_INVALIDARG);
        }
        let (a, b) = (r.end_of(which)?.get(), to.end_of(target)?.get());
        Ok(a.cmp(&b) as i32)
    }
    find_attribute(r, id: i32, wanted: Variant, backward: i32) -> This {
        if id == FLOW {
            let (doc, a, b) = r.now()?;
            let found = wanted.as_int().filter(|v| (0..2).contains(v)).and_then(|v| doc.find_flow((a, b), v == 1, backward != 0));
            return Ok(found.map_or(null_mut(), |(a, b)| r.with(a, b)));
        }
        // every other attribute is the same in the whole text
        let same = r.attribute(id)?.is_some_and(|v| v.vt == wanted.vt && v.as_int() == wanted.as_int() && v.as_bool() == wanted.as_bool());
        Ok(if same { r.with(r.start.get(), r.end.get()) } else { null_mut() })
    }
    find_text(r, text: *mut u16, backward: i32, ignore_case: i32) -> This {
        let what = r.field().api.aut.read(text);
        if what.is_empty() {
            return Err(E_INVALIDARG);
        }
        let (doc, a, b) = r.now()?;
        Ok(doc.find((a, b), &what, backward != 0, ignore_case != 0).map_or(null_mut(), |(a, b)| r.with(a, b)))
    }
    attribute_value(r, id: i32) -> Variant {
        if let Some(v) = r.attribute(id)? {
            return Ok(v);
        }
        Ok(r.field().api.uia.map_or(Variant::pointer(VT_UNKNOWN, null_mut::<c_void>()), |core| reserved(core.not_supported)))
    }
    rectangles(r) -> *mut c_void {
        // an empty range has none
        let (doc, a, b) = r.now()?;
        let v = r.field().view()?;
        let seen = v.snap.visible(v.at);
        let host = r.field().shared.host().ok_or(NOT_AVAILABLE)?;
        let mut all: Vec<f64> = Vec::new();
        for q in doc.rects(a, b).into_iter().map(|q| cut(q, seen)).filter(|q| !empty(*q)) {
            let q = host.to_screen(q);
            all.extend([q[0], q[1], q[2] - q[0], q[3] - q[1]].map(f64::from));
        }
        Ok(r.field().api.aut.doubles(&all))
    }
    enclosing_element(r) -> This {
        r.field().view()?;
        reference(r.field);
        Ok(r.field)
    }
    get_text(r, most: i32) -> *mut u16 {
        let (doc, a, b) = r.now()?;
        if most < -1 {
            return Err(E_INVALIDARG);
        }
        let mut text = &doc.text[a..b];
        // the limit counts the units of the string, and cuts no character
        if let Ok(most) = usize::try_from(most) {
            let mut units = 0;
            let cut = text.char_indices().find(|(_, c)| { units += c.len_utf16(); units > most }).map_or(text.len(), |(i, _)| i);
            text = &text[..cut];
        }
        Ok(r.field().api.aut.string(text))
    }
    shift(r, unit: i32, count: i32) -> i32 {
        let (doc, a, b) = r.now()?;
        let unit = Unit::new(unit).ok_or(E_INVALIDARG)?;
        if count == 0 {
            return Ok(0);
        }
        let ((a, b), done) = doc.shift(unit, (a, b), count);
        r.set(a, b);
        Ok(done)
    }
    move_end(r, which: i32, unit: i32, count: i32) -> i32 {
        let (doc, a, b) = r.now()?;
        r.set(a, b);
        let (at, done) = doc.step(Unit::new(unit).ok_or(E_INVALIDARG)?, r.end_of(which)?.get(), count);
        if done != 0 {
            r.put(which, at);
        }
        Ok(done)
    }
    children(r) -> *mut c_void { r.now()?; Ok(r.field().api.aut.objects(&[])) }
}

actions! {
    expand(r, unit: i32) {
        let (doc, a, _) = r.now()?;
        let (a, b) = doc.enclosing(Unit::new(unit).ok_or(E_INVALIDARG)?, a);
        r.set(a, b);
        Ok(())
    }
    move_end_to(r, which: i32, to: This, target: i32) {
        // SAFETY: a range given by the client.
        let to = unsafe { other(to) }?;
        if r.field().key != to.field().key {
            return Err(E_INVALIDARG);
        }
        r.end_of(which)?;
        r.put(which, to.end_of(target)?.get());
        Ok(())
    }
    select(r) {
        let (_, a, b) = r.now()?;
        let key = r.field().key.ok_or(NOT_AVAILABLE)?;
        if r.field().shared.act(key, AccessAction::Select(a, b)) { Ok(()) } else { Err(INVALID_OPERATION) }
    }
    // there is one selection
    change_selection(_r) { Err(INVALID_OPERATION) }
    scroll_into_view(r, _top: i32) {
        // shows the field; the tree has no way to scroll inside it without
        // moving the caret
        let key = r.field().key.ok_or(NOT_AVAILABLE)?;
        r.now()?;
        r.field().shared.act(key, AccessAction::Reveal);
        Ok(())
    }
}

static TABLE: Table<21> = Table([
    query as *const c_void,
    add_ref as *const c_void,
    drop_ref as *const c_void,
    clone as *const c_void,
    compare as *const c_void,
    compare_ends as *const c_void,
    expand as *const c_void,
    find_attribute as *const c_void,
    find_text as *const c_void,
    attribute_value as *const c_void,
    rectangles as *const c_void,
    enclosing_element as *const c_void,
    get_text as *const c_void,
    shift as *const c_void,
    move_end as *const c_void,
    move_end_to as *const c_void,
    select as *const c_void,
    change_selection as *const c_void,
    change_selection as *const c_void,
    scroll_into_view as *const c_void,
    children as *const c_void,
]);
