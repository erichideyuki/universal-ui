// SPDX-License-Identifier: MPL-2.0

//! The UI Automation provider: one object for each node, with every interface;
//! `GetPatternProvider` says which ones the node has. The order of the methods
//! is that of `UIAutomationCore.idl`.

use alloc::boxed::Box;
use alloc::format;
use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::Cell;
use core::ffi::c_void;
use core::ops::Deref;
use core::ptr::null_mut;

use uui_core::{Access, AccessAction, Checked, Live, Popup, Rect, Role};

use crate::com::*;
use crate::snap::{Entry, Key, Snap, cut, empty, number};
use crate::text::Doc;
use crate::{Api, Shared, WindowAction, range};

/// `UiaRootObjectId`.
pub const ROOT_OBJECT: i32 = -25;

const IID_SIMPLE: Guid = Guid::new(0xd6dd68d1_86fd_4332_8666_9abedea2d24c);
const IID_FRAGMENT: Guid = Guid::new(0xf7063da8_8359_439c_9297_bbc5299a7d87);
const IID_ROOT: Guid = Guid::new(0x620ce2a5_ab8f_40a9_86cb_de3c75599b58);
const IID_INVOKE: Guid = Guid::new(0x54fcb24b_e18e_47a2_b4d3_eccbe77599a2);
const IID_TOGGLE: Guid = Guid::new(0x56d00bd0_c4f4_433c_a836_1a52a57e0892);
const IID_VALUE: Guid = Guid::new(0xc7935180_6fb3_4201_b174_7df73adbf64a);
const IID_RANGE_VALUE: Guid = Guid::new(0x36dc7aef_33e6_4691_afe1_2be7274b3d33);
const IID_SELECTION: Guid = Guid::new(0xfb8b03af_3bdf_48d4_bd36_1a65793be168);
const IID_SELECTION2: Guid = Guid::new(0x14f68475_ee1c_44f6_a869_d239381f0fe7);
const IID_SELECTION_ITEM: Guid = Guid::new(0x2acad808_b2d4_452d_a407_91ff1ad167b2);
const IID_EXPAND: Guid = Guid::new(0xd847d3a5_cab0_4a98_8c32_ecb45c59ad24);
const IID_SCROLL_ITEM: Guid = Guid::new(0x2360c714_4bf1_4b26_ba65_9b21316127eb);
const IID_GRID: Guid = Guid::new(0xb17d6187_0907_464b_a168_0ef17a1572b1);
const IID_GRID_ITEM: Guid = Guid::new(0xd02541f1_fb81_4d64_ae32_f520f8a6dbd1);
const IID_TABLE: Guid = Guid::new(0x9c860395_97b3_490a_b52a_858cc22af166);
const IID_TABLE_ITEM: Guid = Guid::new(0xb9734fa6_771f_4d78_9c90_2517999349cd);
const IID_WINDOW: Guid = Guid::new(0x987df77b_db06_4d77_8f8a_86a9c3bb90b9);
const IID_TEXT: Guid = Guid::new(0x3589c92c_63f3_4367_99bb_ada653b77cf2);
const IID_TEXT2: Guid = Guid::new(0x0dc5e6ed_3e16_4bf1_8f9a_a979878bc195);

/// Places of the interfaces in [`Element::tables`].
const SIMPLE: usize = 0;
const FRAGMENT: usize = 1;
const ROOT: usize = 2;
const INVOKE: usize = 3;
const TOGGLE: usize = 4;
const VALUE: usize = 5;
const RANGE_VALUE: usize = 6;
const SELECTION: usize = 7;
const SELECTION_ITEM: usize = 8;
const EXPAND: usize = 9;
const SCROLL_ITEM: usize = 10;
const GRID: usize = 11;
const GRID_ITEM: usize = 12;
const TABLE: usize = 13;
const TABLE_ITEM: usize = 14;
const WINDOW: usize = 15;
const TEXT: usize = 16;
const COUNT: usize = 17;

/// An object for a client. A pointer to an interface is the address of its
/// entry in `tables`.
#[repr(C)]
pub struct Element {
    tables: [*const c_void; COUNT],
    refs: Cell<u32>,
    pub shared: Rc<Shared>,
    pub api: Api,
    pub key: Option<Key>,
}

/// A node as it is now.
pub struct View {
    pub snap: Rc<Snap>,
    pub at: usize,
}

impl Deref for View {
    type Target = Entry;
    fn deref(&self) -> &Entry {
        &self.snap.entries[self.at]
    }
}

/// Makes an object with one reference, as `IRawElementProviderSimple`.
pub fn element(shared: &Rc<Shared>, api: Api, key: Option<Key>) -> This {
    let tables = [
        (&raw const SIMPLE_TABLE).cast(),
        (&raw const FRAGMENT_TABLE).cast(),
        (&raw const ROOT_TABLE).cast(),
        (&raw const INVOKE_TABLE).cast(),
        (&raw const TOGGLE_TABLE).cast(),
        (&raw const VALUE_TABLE).cast(),
        (&raw const RANGE_VALUE_TABLE).cast(),
        (&raw const SELECTION_TABLE).cast(),
        (&raw const SELECTION_ITEM_TABLE).cast(),
        (&raw const EXPAND_TABLE).cast(),
        (&raw const SCROLL_ITEM_TABLE).cast(),
        (&raw const GRID_TABLE).cast(),
        (&raw const GRID_ITEM_TABLE).cast(),
        (&raw const TABLE_TABLE).cast(),
        (&raw const TABLE_ITEM_TABLE).cast(),
        (&raw const WINDOW_TABLE).cast(),
        (&raw const TEXT_TABLE).cast(),
    ];
    Box::into_raw(Box::new(Element { tables, refs: Cell::new(1), shared: shared.clone(), api, key })).cast()
}

/// The object behind a pointer to its interface `I`.
///
/// # Safety
/// `this` came from [`element`], moved to the entry `I`, and is still held.
unsafe fn elem<'a, const I: usize>(this: This) -> &'a Element {
    // SAFETY: by the contract, and `tables` is the first field.
    unsafe { &*this.sub(I).cast::<Element>() }
}

unsafe extern "system" fn query<const I: usize>(this: This, id: *const Guid, out: *mut This) -> Hr {
    // SAFETY: a COM call: `this` is held by the caller, `id` is valid.
    let (el, id) = unsafe { (elem::<I>(this), *id) };
    let place = match id {
        IID_UNKNOWN | IID_SIMPLE => Some(SIMPLE),
        IID_FRAGMENT => Some(FRAGMENT),
        IID_ROOT => el.key.is_none().then_some(ROOT),
        IID_INVOKE => Some(INVOKE),
        IID_TOGGLE => Some(TOGGLE),
        IID_VALUE => Some(VALUE),
        IID_RANGE_VALUE => Some(RANGE_VALUE),
        IID_SELECTION | IID_SELECTION2 => Some(SELECTION),
        IID_SELECTION_ITEM => Some(SELECTION_ITEM),
        IID_EXPAND => Some(EXPAND),
        IID_SCROLL_ITEM => Some(SCROLL_ITEM),
        IID_GRID => Some(GRID),
        IID_GRID_ITEM => Some(GRID_ITEM),
        IID_TABLE => Some(TABLE),
        IID_TABLE_ITEM => Some(TABLE_ITEM),
        IID_WINDOW => Some(WINDOW),
        IID_TEXT | IID_TEXT2 => Some(TEXT),
        _ => None,
    };
    // SAFETY: `out` is the caller's; `this` minus `I` is the first table.
    unsafe {
        answer(out, || {
            let place = place.ok_or(E_NOINTERFACE)?;
            el.refs.set(el.refs.get() + 1);
            Ok(this.sub(I).add(place))
        })
    }
}

unsafe extern "system" fn add_ref<const I: usize>(this: This) -> u32 {
    // SAFETY: a COM call.
    let el = unsafe { elem::<I>(this) };
    el.refs.set(el.refs.get() + 1);
    el.refs.get()
}

unsafe extern "system" fn drop_ref<const I: usize>(this: This) -> u32 {
    // SAFETY: a COM call; the last reference gives back the box of `element`.
    unsafe {
        let left = elem::<I>(this).refs.get() - 1;
        elem::<I>(this).refs.set(left);
        if left == 0 {
            drop(Box::from_raw(this.sub(I).cast::<Element>()));
        }
        left
    }
}

macro_rules! table {
    ($table:ident[$n:literal] = $i:ident; $($method:ident),* $(,)?) => {
        static $table: Table<{ $n + 3 }> = Table([
            query::<$i> as *const c_void, add_ref::<$i> as *const c_void, drop_ref::<$i> as *const c_void, $($method as *const c_void),*
        ]);
    };
}

/// Methods that answer one value, the last parameter.
macro_rules! methods {
    ($i:ident; $($name:ident($el:ident $(, $arg:ident: $t:ty)*) -> $out:ty $body:block)*) => {$(
        unsafe extern "system" fn $name(this: This $(, $arg: $t)*, out: *mut $out) -> Hr {
            // SAFETY: a COM call: `this` is an interface `$i` held by the
            // caller, and `out` is its place for the answer. In the bodies, a
            // pointer just made moves inside its own tables, and the window
            // is ours.
            unsafe {
                let $el = elem::<$i>(this);
                answer(out, || $body)
            }
        }
    )*};
}

/// Methods that do something.
macro_rules! actions {
    ($i:ident; $($name:ident($el:ident $(, $arg:ident: $t:ty)*) $body:block)*) => {$(
        unsafe extern "system" fn $name(this: This $(, $arg: $t)*) -> Hr {
            // SAFETY: a COM call: `this` is an interface `$i` held by the caller.
            let $el = unsafe { elem::<$i>(this) };
            attempt(|| $body)
        }
    )*};
}

impl Element {
    pub fn view(&self) -> Result<View, Hr> {
        let snap = self.shared.snap().ok_or(NOT_AVAILABLE)?;
        let at = snap.find(self.key).ok_or(NOT_AVAILABLE)?;
        Ok(View { snap, at })
    }

    fn node(&self) -> Result<Key, Hr> {
        self.key.ok_or(INVALID_OPERATION)
    }

    fn make(&self, snap: &Snap, at: usize) -> This {
        element(&self.shared, self.api, snap.entries[at].key)
    }

    fn maybe(&self, snap: &Snap, at: Option<usize>) -> This {
        at.map_or(null_mut(), |at| self.make(snap, at))
    }

    /// The same as `IRawElementProviderFragment`.
    fn fragment(&self, snap: &Snap, at: Option<usize>) -> This {
        let p = self.maybe(snap, at);
        // SAFETY: a pointer just made, moved inside its tables.
        if p.is_null() { p } else { unsafe { p.add(FRAGMENT) } }
    }

    fn array(&self, snap: &Snap, at: impl IntoIterator<Item = usize>) -> *mut c_void {
        let all: Vec<This> = at.into_iter().map(|i| self.make(snap, i)).collect();
        self.api.aut.objects(&all)
    }

    /// Does something of this node, as the user would.
    fn act(&self, action: AccessAction) -> Result<(), Hr> {
        let key = self.node()?;
        let v = self.view()?;
        if v.access.disabled && action != AccessAction::Reveal {
            return Err(NOT_ENABLED);
        }
        if self.shared.act(key, action) { Ok(()) } else { Err(INVALID_OPERATION) }
    }

    /// Text of the field, when the node is one.
    pub fn doc(&self) -> Result<Doc, Hr> {
        let v = self.view()?;
        let Some((id, None)) = self.key else { return Err(NOT_AVAILABLE) };
        let access = self.shared.host().and_then(|h| h.text(id)).ok_or(NOT_AVAILABLE)?;
        Ok(Doc { text: v.access.value.clone().unwrap_or_default(), access })
    }

    fn is_text(&self, v: &View) -> bool {
        is_field(v.access.role) && self.key.is_some_and(|(id, item)| item.is_none() && self.shared.host().is_some_and(|h| h.text(id).is_some()))
    }

    pub fn read_only(&self, v: &View) -> bool {
        v.access.read_only || v.access.disabled || !(self.is_text(v) || v.access.role == Role::Slider)
    }

    fn screen(&self, r: Rect) -> Rect {
        self.shared.host().map_or(r, |h| h.to_screen(r))
    }

    /// The interface of a pattern, when the node has it.
    fn pattern(&self, v: &View, id: i32) -> Option<usize> {
        let (a, snap, at) = (&v.access, &v.snap, v.at);
        if at == 0 {
            return (id == 10009).then_some(WINDOW);
        }
        let expands = snap.expands(at).is_some();
        let (place, has) = match id {
            10000 => (INVOKE, invokes(a, expands)),
            10001 | 10034 => (SELECTION, !snap.choices(at).is_empty()),
            10002 => (VALUE, a.value.is_some() || is_field(a.role)),
            10003 => (RANGE_VALUE, a.range.is_some()),
            10005 => (EXPAND, expands),
            10006 => (GRID, snap.is_table(at)),
            10007 => (GRID_ITEM, self.cell(v).is_some()),
            10009 => (WINDOW, a.role == Role::Dialog || a.role == Role::Window),
            10010 => (SELECTION_ITEM, snap.is_selectable(at)),
            10012 => (TABLE, snap.is_table(at)),
            10013 => (TABLE_ITEM, self.cell(v).is_some()),
            10014 | 10024 => (TEXT, self.is_text(v)),
            10015 => (TOGGLE, a.checked.is_some() && a.role != Role::Radio),
            10017 => (SCROLL_ITEM, true),
            _ => return None,
        };
        has.then_some(place)
    }

    /// Table, row and column, from 0, of a cell that is not in the header.
    fn cell(&self, v: &View) -> Option<(usize, i32, i32)> {
        let (row, column) = v.access.cell.filter(|c| c.0 > 0 && c.1 > 0)?;
        if matches!(v.access.role, Role::Row | Role::Table | Role::Grid) {
            return None;
        }
        Some((v.snap.table_of(v.at)?, row as i32 - 1, column as i32 - 1))
    }

    fn property(&self, id: i32) -> Result<Variant, Hr> {
        let v = self.view()?;
        let (a, aut) = (&v.access, &self.api.aut);
        let text = |s: &str| if s.is_empty() { Variant::EMPTY } else { aut.text(s) };
        // the window itself says its name and state, by its handle; without a
        // title of the system it would be taken for a pane
        if v.at == 0 {
            return Ok(match id {
                // a pane, when it is a control in the window of somebody else
                30003 => Variant::int(if a.role == Role::Window { 50032 } else { 50033 }),
                30024 => text("universal-ui"),
                30016 | 30017 => Variant::bool(true),
                _ => Variant::EMPTY,
            });
        }
        Ok(match id {
            30003 => Variant::int(control_type(a)),
            30004 => self.shared.host().and_then(|h| h.role_name(a.role)).map_or(Variant::EMPTY, |n| text(&n)),
            // an empty name is an answer too: it says that there is none
            30005 => aut.text(&a.name),
            30006 => text(&a.shortcut),
            30008 => Variant::bool(self.shared.host().is_some_and(|h| h.active()) && v.snap.focus() == Some(v.at)),
            30009 => Variant::bool(v.snap.focusable(v.at)),
            30010 => Variant::bool(!a.disabled),
            30013 => text(if a.description.is_empty() { &a.placeholder } else { &a.description }),
            30016 | 30017 => Variant::bool(true),
            30019 => Variant::bool(a.password),
            30022 => Variant::bool(empty(v.snap.visible(v.at))),
            30023 => Variant::int(a.vertical.map_or(0, |v| if v { 2 } else { 1 })),
            30024 => text("universal-ui"),
            30025 => Variant::bool(a.required),
            30026 => text(order(a.sorted)),
            30101 => text(aria_role(a.role)),
            30102 => text(&aria_properties(a)),
            30103 => Variant::bool(!a.invalid),
            30104 => match v.snap.popup_of(v.at) {
                Some(p) => Variant::pointer(VT_UNKNOWN | VT_ARRAY, self.array(&v.snap, [p])),
                None => Variant::EMPTY,
            },
            30135 => Variant::int(live(a).map_or(0, |l| if l == Live::Polite { 1 } else { 2 })),
            30152 => v.snap.position(v.at).map_or(Variant::EMPTY, |p| Variant::int(p.0 as i32)),
            30153 => v.snap.position(v.at).map_or(Variant::EMPTY, |p| Variant::int(p.1 as i32)),
            30154 => a.level.map_or(Variant::EMPTY, |l| Variant::int(l as i32)),
            30157 if a.role == Role::Navigation => Variant::int(80003),
            30159 => text(&a.description),
            30173 if a.role == Role::Heading => Variant::int(80050 + a.level.unwrap_or(1).min(9) as i32),
            30174 => Variant::bool(a.role == Role::Dialog),
            _ => Variant::EMPTY,
        })
    }
}

pub fn is_field(role: Role) -> bool {
    matches!(role, Role::TextField | Role::SearchField | Role::ComboBox | Role::SpinButton)
}

/// Direction of the order of a column, as a status.
pub fn order(sorted: Option<bool>) -> &'static str {
    sorted.map_or("", |up| if up { "ascending" } else { "descending" })
}

/// Pressing it does something that is not choosing, checking or opening.
fn invokes(a: &Access, expands: bool) -> bool {
    match a.role {
        Role::Button => a.checked.is_none() && !expands && a.selected.is_none(),
        Role::MenuItem => !expands,
        Role::Link | Role::ColumnHeader => true,
        _ => false,
    }
}

/// How changes are told: an alert is told at once even if it does not say so.
pub fn live(a: &Access) -> Option<Live> {
    a.live.or((a.role == Role::Alert).then_some(Live::Assertive))
}

fn control_type(a: &Access) -> i32 {
    50000
        + match a.role {
            Role::Button | Role::Switch => 0,
            Role::CheckBox => 2,
            Role::ComboBox => 3,
            Role::TextField | Role::SearchField => 4,
            Role::Link => 5,
            Role::Image => 6,
            Role::ListItem => 7,
            Role::List => 8,
            Role::Menu => 9,
            Role::MenuBar => 10,
            Role::MenuItem => 11,
            Role::Progress => 12,
            Role::Radio => 13,
            Role::Slider => 15,
            Role::SpinButton => 16,
            Role::Status if a.live.is_none() => 17,
            Role::TabList => 18,
            Role::Tab => 19,
            Role::Text | Role::Heading => 20,
            Role::ToolBar => 21,
            Role::Tooltip => 22,
            Role::Tree => 23,
            Role::TreeItem => 24,
            Role::Group | Role::Navigation | Role::Status | Role::Alert | Role::None => 26,
            Role::Grid => 28,
            Role::Row | Role::Cell => 29,
            Role::Dialog | Role::Window => 32,
            Role::TabPanel => 33,
            Role::ColumnHeader => 35,
            Role::Table => 36,
            Role::Separator => 38,
        }
}

fn aria_role(role: Role) -> &'static str {
    match role {
        Role::None | Role::Text | Role::Window => "",
        Role::Heading => "heading",
        Role::Button => "button",
        Role::CheckBox => "checkbox",
        Role::Radio => "radio",
        // with its own role, NVDA did not say its changes; see ORIGEM.md
        Role::Switch => "button",
        Role::Slider => "slider",
        Role::Progress => "progressbar",
        Role::TextField => "textbox",
        Role::SearchField => "searchbox",
        Role::ComboBox => "combobox",
        Role::List => "listbox",
        Role::ListItem => "option",
        Role::Tree => "tree",
        Role::TreeItem => "treeitem",
        Role::TabList => "tablist",
        Role::Tab => "tab",
        Role::TabPanel => "tabpanel",
        Role::MenuBar => "menubar",
        Role::Menu => "menu",
        Role::MenuItem => "menuitem",
        Role::Dialog => "dialog",
        Role::Tooltip => "tooltip",
        Role::Status => "status",
        Role::Navigation => "navigation",
        Role::ToolBar => "toolbar",
        Role::Table => "table",
        Role::Grid => "grid",
        Role::Group => "group",
        Role::Separator => "separator",
        Role::Image => "img",
        Role::Row => "row",
        Role::Cell => "gridcell",
        Role::ColumnHeader => "columnheader",
        Role::SpinButton => "spinbutton",
        Role::Link => "link",
        Role::Alert => "alert",
    }
}

/// States with no property of their own, as `name=value` pairs.
fn aria_properties(a: &Access) -> String {
    let mut out = String::new();
    let mut add = |name: &str, value: &str| {
        if !out.is_empty() {
            out.push(';');
        }
        out.push_str(name);
        out.push('=');
        // its delimiters are escaped, and what escapes them
        for c in value.chars() {
            if matches!(c, '\\' | ';' | '=') {
                out.push('\\');
            }
            out.push(c);
        }
    };
    if a.current {
        add("current", if a.role == Role::Navigation || a.level.is_some() { "true" } else { "page" });
    }
    if let Some(popup) = a.popup {
        add("haspopup", match popup {
            Popup::Menu => "menu",
            Popup::List => "listbox",
            Popup::Dialog => "dialog",
        });
    }
    if let Some(up) = a.sorted {
        add("sort", order(Some(up)));
    }
    if !a.placeholder.is_empty() {
        add("placeholder", &a.placeholder);
    }
    if a.multiline {
        add("multiline", "true");
    }
    if a.modal {
        add("modal", "true");
    }
    if let Some(level) = a.level {
        add("level", &format!("{level}"));
    }
    out
}

// ----- the element -----

#[repr(C)]
struct UiaRect([f64; 4]);

fn uia_rect(r: Rect) -> UiaRect {
    UiaRect([r[0], r[1], (r[2] - r[0]).max(0), (r[3] - r[1]).max(0)].map(f64::from))
}

methods! { SIMPLE;
    // the window's thread answers, by COM: the tree is only there
    options(_el) -> i32 { Ok(0x2 | 0x20) }
    pattern_provider(el, id: i32) -> This {
        let v = el.view()?;
        let Some(place) = el.pattern(&v, id) else { return Ok(null_mut()) };
        Ok(element(&el.shared, el.api, el.key).add(place))
    }
    property_value(el, id: i32) -> Variant { el.property(id) }
    host(el) -> This {
        let mut out = null_mut();
        if el.key.is_none() && let Some(core) = el.api.uia {
            (core.host_provider)(el.shared.window, &mut out);
        }
        Ok(out)
    }
}
table! { SIMPLE_TABLE[4] = SIMPLE; options, pattern_provider, property_value, host }

/// `[3, node, node, item]`: 3 (`UiaAppendRuntimeId`) puts the window's own
/// before it. `None` in the window, which has its own.
pub fn runtime_id(key: Option<Key>) -> Option<[i32; 4]> {
    let (id, item) = key?;
    let n = number(id);
    Some([3, (n >> 32) as i32, n as i32, item.map_or(0, |i| i as i32 + 1)])
}

methods! { FRAGMENT;
    navigate(el, way: i32) -> This {
        let v = el.view()?;
        let to = match way {
            0 => (v.at != 0).then_some(v.parent),
            1 => v.snap.sibling(v.at, false),
            2 => v.snap.sibling(v.at, true),
            3 => v.snap.children(v.at).next(),
            4 => v.snap.children(v.at).next_back(),
            _ => return Err(E_INVALIDARG),
        };
        Ok(el.fragment(&v.snap, to))
    }
    get_runtime_id(el) -> *mut c_void { Ok(runtime_id(el.key).map_or(null_mut(), |id| el.api.aut.ints(&id))) }
    bounds(el) -> UiaRect {
        let v = el.view()?;
        // `IsOffscreen` tells what is scrolled away
        Ok(uia_rect(el.screen(v.snap.place(v.at))))
    }
    embedded_roots(_el) -> *mut c_void { Ok(null_mut()) }
    fragment_root(el) -> This {
        el.view()?;
        Ok(element(&el.shared, el.api, None).add(ROOT))
    }
}
actions! { FRAGMENT;
    set_focus(el) {
        if el.key.is_none() { Ok(()) } else { el.act(AccessAction::Focus) }
    }
}
table! { FRAGMENT_TABLE[6] = FRAGMENT; navigate, get_runtime_id, bounds, embedded_roots, set_focus, fragment_root }

methods! { ROOT;
    from_point(el, x: f64, y: f64) -> This {
        let v = el.view()?;
        let (x, y) = el.shared.host().ok_or(NOT_AVAILABLE)?.to_client(x as i32, y as i32);
        Ok(el.fragment(&v.snap, Some(v.snap.at_point(x, y))))
    }
    get_focus(el) -> This {
        let v = el.view()?;
        Ok(el.fragment(&v.snap, v.snap.focus()))
    }
}
table! { ROOT_TABLE[2] = ROOT; from_point, get_focus }

// ----- the patterns -----

actions! { INVOKE; invoke(el) { el.act(AccessAction::Activate) } }
table! { INVOKE_TABLE[1] = INVOKE; invoke }

actions! { TOGGLE; toggle(el) { el.act(AccessAction::Activate) } }
methods! { TOGGLE;
    toggle_state(el) -> i32 {
        Ok(match el.view()?.access.checked.unwrap_or_default() {
            Checked::Off => 0,
            Checked::On => 1,
            Checked::Mixed => 2,
        })
    }
}
table! { TOGGLE_TABLE[2] = TOGGLE; toggle, toggle_state }

unsafe extern "system" fn set_value(this: This, text: *const u16) -> Hr {
    // SAFETY: a COM call; the text ends in zero.
    let (el, text) = unsafe {
        let mut n = 0;
        while !text.is_null() && *text.add(n) != 0 {
            n += 1;
        }
        let units = if n == 0 { &[] } else { core::slice::from_raw_parts(text, n) };
        (elem::<VALUE>(this), String::from_utf16_lossy(units))
    };
    let done = (|| {
        let v = el.view()?;
        if v.access.disabled {
            return Err(NOT_ENABLED);
        }
        let (id, _) = el.node()?;
        if v.access.role == Role::Slider && !v.access.read_only {
            let (_, least, most) = el.range()?;
            let to = text.trim().parse().ok().filter(|n| (least..=most).contains(n)).ok_or(E_INVALIDARG)?;
            return el.act(AccessAction::SetValue(to));
        }
        if el.read_only(&v) || !el.shared.write(id, &text) {
            return Err(INVALID_OPERATION);
        }
        Ok(())
    })();
    done.err().unwrap_or(S_OK)
}
methods! { VALUE;
    value(el) -> *mut u16 {
        let v = el.view()?;
        if v.access.password { Err(E_ACCESSDENIED) } else { Ok(el.api.aut.string(v.access.value.as_deref().unwrap_or(""))) }
    }
    value_read_only(el) -> i32 { Ok(el.read_only(&el.view()?).into()) }
}
table! { VALUE_TABLE[3] = VALUE; set_value, value, value_read_only }

impl Element {
    fn range(&self) -> Result<(i32, i32, i32), Hr> {
        self.view()?.access.range.ok_or(NOT_AVAILABLE)
    }
}
actions! { RANGE_VALUE;
    set_range(el, to: f64) {
        let (_, least, most) = el.range()?;
        if !(to >= f64::from(least) && to <= f64::from(most)) {
            return Err(E_INVALIDARG);
        }
        // half away from zero; `round` is not in `core`
        el.act(AccessAction::SetValue((to + if to < 0.0 { -0.5 } else { 0.5 }) as i32))
    }
}
methods! { RANGE_VALUE;
    range_now(el) -> f64 { Ok(el.range()?.0.into()) }
    range_read_only(el) -> i32 {
        let v = el.view()?;
        Ok((v.access.disabled || v.access.read_only || v.access.role == Role::Progress).into())
    }
    range_most(el) -> f64 { Ok(el.range()?.2.into()) }
    range_least(el) -> f64 { Ok(el.range()?.1.into()) }
    range_large(el) -> f64 { let (_, a, b) = el.range()?; Ok((f64::from(b) - f64::from(a)).max(10.0) / 10.0) }
    range_small(el) -> f64 { el.range()?; Ok(1.0) }
}
table! { RANGE_VALUE_TABLE[7] = RANGE_VALUE; set_range, range_now, range_read_only, range_most, range_least, range_large, range_small }

impl Element {
    fn chosen(&self) -> Result<(View, Vec<usize>), Hr> {
        let v = self.view()?;
        let all = v.snap.chosen(v.at);
        Ok((v, all))
    }
}
methods! { SELECTION;
    selection(el) -> *mut c_void { let (v, all) = el.chosen()?; Ok(el.array(&v.snap, all)) }
    multiple(el) -> i32 { Ok(el.view()?.access.multiselect.into()) }
    // tabs always have a current one; of the others the tree does not say
    selection_required(el) -> i32 { Ok((el.view()?.access.role == Role::TabList).into()) }
    first_selected(el) -> This { let (v, all) = el.chosen()?; Ok(el.maybe(&v.snap, all.first().copied())) }
    last_selected(el) -> This { let (v, all) = el.chosen()?; Ok(el.maybe(&v.snap, all.last().copied())) }
    current_selected(el) -> This {
        let (v, all) = el.chosen()?;
        let active = v.access.active_item;
        let current = all.iter().copied().find(|i| active.is_some() && v.snap.entries[*i].key.is_some_and(|k| k.1 == active));
        Ok(el.maybe(&v.snap, current.or(all.first().copied())))
    }
    selected_count(el) -> i32 { Ok(el.chosen()?.1.len() as i32) }
}
table! { SELECTION_TABLE[7] = SELECTION; selection, multiple, selection_required, first_selected, last_selected, current_selected, selected_count }

actions! { SELECTION_ITEM;
    select(el) {
        // pressing a chosen item of a tree opens or closes it
        let v = el.view()?;
        if v.snap.is_settled(v.at) { Ok(()) } else { el.act(AccessAction::Activate) }
    }
    // the components have no way yet to add one item to a choice
    select_also(el) {
        let v = el.view()?;
        let first = v.snap.selection_container(v.at).is_none_or(|c| v.snap.chosen(c).is_empty());
        if v.snap.is_selected(v.at) { Ok(()) } else if first { el.act(AccessAction::Activate) } else { Err(INVALID_OPERATION) }
    }
    unselect(el) {
        let v = el.view()?;
        if v.snap.is_selected(v.at) { Err(INVALID_OPERATION) } else { Ok(()) }
    }
}
methods! { SELECTION_ITEM;
    is_selected(el) -> i32 { let v = el.view()?; Ok(v.snap.is_selected(v.at).into()) }
    container(el) -> This { let v = el.view()?; Ok(el.maybe(&v.snap, v.snap.selection_container(v.at))) }
}
table! { SELECTION_ITEM_TABLE[5] = SELECTION_ITEM; select, select_also, unselect, is_selected, container }

impl Element {
    fn open(&self, on: bool) -> Result<(), Hr> {
        let v = self.view()?;
        if v.snap.expands(v.at) == Some(on) {
            return Ok(());
        }
        match self.act(if on { AccessAction::Expand } else { AccessAction::Collapse }) {
            // pressing it is what opens it
            Err(INVALID_OPERATION) => self.act(AccessAction::Activate),
            done => done,
        }
    }
}
actions! { EXPAND;
    expand(el) { el.open(true) }
    collapse(el) { el.open(false) }
}
methods! { EXPAND;
    expand_state(el) -> i32 { let v = el.view()?; Ok(v.snap.expands(v.at).map_or(3, i32::from)) }
}
table! { EXPAND_TABLE[3] = EXPAND; expand, collapse, expand_state }

actions! { SCROLL_ITEM; scroll_into_view(el) { el.act(AccessAction::Reveal) } }
table! { SCROLL_ITEM_TABLE[1] = SCROLL_ITEM; scroll_into_view }

methods! { GRID;
    grid_item(el, row: i32, column: i32) -> This {
        let v = el.view()?;
        let (rows, columns) = v.access.cell.ok_or(NOT_AVAILABLE)?;
        if row < 0 || column < 0 || row as u32 >= rows || column as u32 >= columns {
            return Err(E_INVALIDARG);
        }
        // a row scrolled away has no object
        Ok(el.maybe(&v.snap, v.snap.cell(v.at, row as u32 + 1, column as u32 + 1)))
    }
    row_count(el) -> i32 { Ok(el.view()?.access.cell.ok_or(NOT_AVAILABLE)?.0 as i32) }
    column_count(el) -> i32 { Ok(el.view()?.access.cell.ok_or(NOT_AVAILABLE)?.1 as i32) }
}
table! { GRID_TABLE[3] = GRID; grid_item, row_count, column_count }

impl Element {
    fn place(&self) -> Result<(View, (usize, i32, i32)), Hr> {
        let v = self.view()?;
        let c = self.cell(&v).ok_or(NOT_AVAILABLE)?;
        Ok((v, c))
    }
}
methods! { GRID_ITEM;
    row(el) -> i32 { Ok(el.place()?.1.1) }
    column(el) -> i32 { Ok(el.place()?.1.2) }
    span(_el) -> i32 { Ok(1) }
    grid(el) -> This { let (v, c) = el.place()?; Ok(el.make(&v.snap, c.0)) }
}
table! { GRID_ITEM_TABLE[5] = GRID_ITEM; row, column, span, span, grid }

methods! { TABLE;
    row_headers(el) -> *mut c_void { let v = el.view()?; Ok(el.array(&v.snap, [])) }
    column_headers(el) -> *mut c_void {
        let v = el.view()?;
        let all = (v.at + 1..v.snap.entries.len()).take_while(|i| v.snap.inside(*i, v.at));
        Ok(el.array(&v.snap, all.filter(|i| v.snap.entries[*i].access.role == Role::ColumnHeader)))
    }
    major(_el) -> i32 { Ok(0) }
}
table! { TABLE_TABLE[3] = TABLE; row_headers, column_headers, major }

methods! { TABLE_ITEM;
    item_row_headers(el) -> *mut c_void { let v = el.view()?; Ok(el.array(&v.snap, [])) }
    item_column_headers(el) -> *mut c_void {
        let (v, (table, _, column)) = el.place()?;
        Ok(el.array(&v.snap, v.snap.cell(table, 0, column as u32 + 1)))
    }
}
table! { TABLE_ITEM_TABLE[2] = TABLE_ITEM; item_row_headers, item_column_headers }

impl Element {
    /// The dialog, or `None` for the window.
    fn window(&self, action: WindowAction) -> Result<(), Hr> {
        self.view()?;
        let dialog = self.key.map(|k| k.0);
        let done = self.shared.host().is_some_and(|h| h.window(dialog, action));
        self.shared.now.take();
        if done { Ok(()) } else { Err(INVALID_OPERATION) }
    }
}
impl Element {
    /// A question about the window; false in a dialog, which has one size.
    fn of_window(&self, ask: impl FnOnce(crate::com::User, isize) -> bool) -> Result<bool, Hr> {
        self.view()?;
        Ok(self.key.is_none() && self.shared.user().is_some_and(|u| ask(u, self.shared.window)))
    }

    /// `GWL_STYLE` has a bit.
    fn style(&self, bit: i32) -> Result<i32, Hr> {
        // SAFETY: only asks about our window.
        Ok(self.of_window(|u, w| unsafe { (u.style)(w, -16) } & bit != 0)?.into())
    }
}
actions! { WINDOW;
    visual_state(el, state: i32) {
        match (state, el.key) {
            (0, Some(_)) => el.view().map(|_| ()),
            (0, None) => el.window(WindowAction::Restore),
            (1, None) => el.window(WindowAction::Maximize),
            (2, None) => el.window(WindowAction::Minimize),
            (0..=2, _) => Err(INVALID_OPERATION),
            _ => Err(E_INVALIDARG),
        }
    }
    close(el) { el.window(WindowAction::Close) }
}
methods! { WINDOW;
    wait_idle(el, _milliseconds: i32) -> i32 { el.view()?; Ok(1) }
    can_maximize(el) -> i32 { el.style(0x1_0000) }
    can_minimize(el) -> i32 { el.style(0x2_0000) }
    visual_state_now(el) -> i32 {
        Ok(if el.of_window(|u, w| (u.iconic)(w) != 0)? { 2 } else { el.of_window(|u, w| (u.zoomed)(w) != 0)?.into() })
    }
    is_modal(el) -> i32 { Ok(el.view()?.access.modal.into()) }
    // `BlockedByModalWindow` below a dialog, `ReadyForUserInteraction` otherwise
    interaction(el) -> i32 {
        let v = el.view()?;
        Ok(if v.at == 0 && v.snap.entries.iter().any(|e| e.access.modal) { 3 } else { 2 })
    }
    topmost(el) -> i32 { Ok(el.view()?.access.modal.into()) }
}
table! { WINDOW_TABLE[9] = WINDOW; visual_state, close, wait_idle, can_maximize, can_minimize, is_modal, visual_state_now, interaction, topmost }

/// `UiaPoint`, two `double`s.
#[cfg(not(target_arch = "x86"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Point([f64; 2]);

/// As words, it goes by value in 32 bits with the alignment of the stack.
#[cfg(target_arch = "x86")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Point([u32; 4]);

impl Point {
    #[cfg(not(target_arch = "x86"))]
    fn at(&self) -> (i32, i32) {
        (self.0[0] as i32, self.0[1] as i32)
    }

    #[cfg(target_arch = "x86")]
    fn at(&self) -> (i32, i32) {
        let v = |i: usize| f64::from_bits(u64::from(self.0[i + 1]) << 32 | u64::from(self.0[i])) as i32;
        (v(0), v(2))
    }
}

impl Element {
    fn text_range(&self, start: usize, end: usize) -> This {
        range::range(element(&self.shared, self.api, self.key), start, end)
    }

    fn ranges(&self, all: &[(usize, usize)]) -> *mut c_void {
        let all: Vec<This> = all.iter().map(|(a, b)| self.text_range(*a, *b)).collect();
        self.api.aut.objects(&all)
    }
}
methods! { TEXT;
    text_selection(el) -> *mut c_void {
        let d = el.doc()?;
        let (a, b) = (d.snap(d.access.anchor), d.snap(d.access.caret));
        Ok(el.ranges(&[(a.min(b), a.max(b))]))
    }
    visible_ranges(el) -> *mut c_void {
        let (v, d) = (el.view()?, el.doc()?);
        let seen = v.snap.visible(v.at);
        let lines: Vec<_> = d.access.lines.iter().filter(|l| !empty(cut(l.rect, seen))).map(|l| (d.snap(l.start), d.snap(l.end))).collect();
        Ok(match (lines.first(), lines.last()) {
            (Some(a), Some(b)) => el.ranges(&[(a.0, b.1)]),
            _ => el.ranges(&[]),
        })
    }
    range_from_child(el, _child: This) -> This { el.view()?; Err(E_INVALIDARG) }
    range_from_point(el, point: Point) -> This {
        let d = el.doc()?;
        let (x, y) = point.at();
        let (x, y) = el.shared.host().ok_or(NOT_AVAILABLE)?.to_client(x, y);
        let at = d.snap(d.at_point(x, y));
        Ok(el.text_range(at, at))
    }
    document(el) -> This { let d = el.doc()?; Ok(el.text_range(0, d.text.len())) }
    // one selection
    text_selection_kind(_el) -> i32 { Ok(1) }
    range_from_annotation(el, _annotation: This) -> This { el.view()?; Err(E_INVALIDARG) }
}
unsafe extern "system" fn caret_range(this: This, active: *mut i32, out: *mut This) -> Hr {
    // SAFETY: a COM call; both places are the caller's.
    unsafe {
        let el = elem::<TEXT>(this);
        if !active.is_null() {
            *active = 0;
        }
        answer(out, || {
            let (v, d) = (el.view()?, el.doc()?);
            if !active.is_null() {
                *active = v.focused.into();
            }
            let at = d.snap(d.access.caret);
            Ok(el.text_range(at, at))
        })
    }
}
table! { TEXT_TABLE[8] = TEXT;
    text_selection, visible_ranges, range_from_child, range_from_point, document, text_selection_kind, range_from_annotation, caret_range
}
