// SPDX-License-Identifier: MPL-2.0

//! What changed between two trees, told to the clients.

use alloc::collections::BTreeMap;
use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::RefCell;
use core::ptr::null_mut;

use uui_core::{Access, AccessText, Checked, Live, Rect, Role};

use crate::com::{This, VT_ARRAY, VT_R8, Variant, release};
use crate::snap::{Key, Snap, empty, number};
use crate::uia::{element, is_field, live, order};
use crate::{Shared, msaa};

/// What the clients know.
pub struct Told {
    snap: Rc<Snap>,
    focus: Option<Key>,
    /// Caret and lines of the field with the focus.
    text: Option<(Key, AccessText)>,
}

impl Told {
    /// The clients do not know where the focus is.
    pub fn without_focus(self) -> Told {
        Told { focus: None, ..self }
    }
}

/// Something that happened to a node; `None` is the window.
#[derive(Clone, Debug, PartialEq)]
enum Event {
    /// Its children are others.
    Children,
    MenuOpened,
    /// Told of the window: the menu is gone.
    MenuClosed,
    WindowOpened,
    WindowClosed,
    Name(String, String),
    Value(String, String),
    /// The value of a password, which is not told.
    Secret,
    Range(i32, i32),
    Checked(Checked, Checked),
    Expanded(Option<bool>, Option<bool>),
    Enabled(bool),
    Invalid(bool),
    Description(String, String),
    Sorted(Option<bool>, Option<bool>),
    Offscreen(bool),
    /// The node with the focus moved, in the client area.
    Place(Rect, Rect),
    /// Chosen, alone.
    Selected,
    /// Chosen with others.
    Added,
    Removed,
    TextChanged,
    TextSelection,
    /// A message to say.
    Live(Live, String),
    Focus,
}

fn tag(k: Option<Key>) -> Option<(u64, Option<usize>)> {
    k.map(|k| (number(k.0), k.1))
}

/// What is said of a live component.
fn message(snap: &Snap, at: usize) -> String {
    let mut out = String::new();
    let mut add = |s: &str| {
        if !s.is_empty() {
            if !out.is_empty() {
                out.push_str(", ");
            }
            out.push_str(s);
        }
    };
    let a = &snap.entries[at].access;
    add(&a.name);
    add(a.value.as_deref().unwrap_or(""));
    add(&a.description);
    // a message may be made of components inside it
    for i in snap.children(at).filter(|i| snap.entries[*i].access.role == Role::Text) {
        add(&snap.entries[i].access.name);
    }
    out
}

/// Structure first, then the states, and the focus after them: what is said of
/// the node with the focus is then up to date.
fn compare(old: &Told, new: &Told) -> Vec<(Option<Key>, Event)> {
    let (a, b) = (&*old.snap, &*new.snap);
    let mut out = Vec::new();
    let mut changed: BTreeMap<Option<usize>, Vec<usize>> = BTreeMap::new();
    let still = new.focus.is_some() && tag(new.focus) == tag(old.focus);
    if !Rc::ptr_eq(&old.snap, &new.snap) {
        let index = |s: &Snap| s.entries.iter().enumerate().map(|(i, e)| (tag(e.key), i)).collect::<BTreeMap<_, _>>();
        let (was, is) = (index(a), index(b));
        let children = |s: &Snap| {
            let mut all: BTreeMap<_, Vec<_>> = BTreeMap::new();
            for e in &s.entries[1..] {
                all.entry(tag(s.entries[e.parent].key)).or_default().push(tag(e.key));
            }
            all
        };
        let (before, after) = (children(a), children(b));
        for (i, e) in a.entries.iter().enumerate().filter(|(_, e)| !is.contains_key(&tag(e.key))) {
            match e.access.role {
                Role::Menu => out.push((None, Event::MenuClosed)),
                Role::Dialog if a.entries[i].layer == i => out.push((None, Event::WindowClosed)),
                _ => {}
            }
        }
        for (i, e) in b.entries.iter().enumerate() {
            let id = tag(e.key);
            let Some(&j) = was.get(&id) else {
                match e.access.role {
                    Role::Menu => out.push((e.key, Event::MenuOpened)),
                    Role::Dialog if e.layer == i => out.push((e.key, Event::WindowOpened)),
                    _ => {}
                }
                if let Some(how) = live(&e.access) {
                    out.push((e.key, Event::Live(how, message(b, i))));
                }
                continue;
            };
            if before.get(&id) != after.get(&id) {
                out.push((e.key, Event::Children));
            }
            states(&a.entries[j].access, &e.access, &mut |event| out.push((e.key, event)));
            if let Some(how) = live(&e.access)
                && message(a, j) != message(b, i)
            {
                out.push((e.key, Event::Live(how, message(b, i))));
            }
            if b.is_selectable(i) && a.is_selected(j) != b.is_selected(i) {
                changed.entry(b.selection_container(i)).or_default().push(i);
            }
            if i != 0 && empty(a.visible(j)) != empty(b.visible(i)) {
                out.push((e.key, Event::Offscreen(empty(b.visible(i)))));
            }
            if still && id == tag(new.focus) && a.place(j) != b.place(i) {
                out.push((e.key, Event::Place(a.place(j), b.place(i))));
            }
        }
        for (within, items) in changed {
            let before = within.and_then(|c| was.get(&tag(b.entries[c].key)));
            selection(a, b, before.copied(), within, &items, &mut out);
        }
    }
    if new.focus.is_some() && tag(new.focus) != tag(old.focus) {
        out.push((new.focus, Event::Focus));
    }
    if let Some((key, now)) = &new.text
        && let Some((_, was)) = old.text.as_ref().filter(|t| tag(Some(t.0)) == tag(Some(*key)))
        && (was.anchor, was.caret) != (now.anchor, now.caret)
    {
        out.push((Some(*key), Event::TextSelection));
    }
    out
}

/// The choice of a component changed. When one item is left, that one tells it;
/// otherwise each one that changed.
fn selection(a: &Snap, b: &Snap, before: Option<usize>, within: Option<usize>, items: &[usize], out: &mut Vec<(Option<Key>, Event)>) {
    let many = within.is_some_and(|c| b.entries[c].access.multiselect);
    let now = within.map_or(Vec::new(), |c| b.chosen(c));
    // Rows scrolled away are not in the tree and may be chosen too. Still, when
    // the choice went from the only one here to another, nothing was added.
    let replaced = || before.is_some_and(|c| a.chosen(c).len() == 1) && items.iter().any(|i| !b.is_selected(*i));
    if let ([one], Some(c)) = (&now[..], within)
        && (!many || b.whole(c) || replaced())
    {
        out.push((b.entries[*one].key, Event::Selected));
        return;
    }
    for i in items {
        let event = match b.is_selected(*i) {
            true if many => Event::Added,
            true => Event::Selected,
            false => Event::Removed,
        };
        // of radio buttons without a group, the one chosen instead tells it
        if within.is_some() || event != Event::Removed {
            out.push((b.entries[*i].key, event));
        }
    }
}

fn states(a: &Access, b: &Access, add: &mut dyn FnMut(Event)) {
    if a.name != b.name {
        add(Event::Name(a.name.clone(), b.name.clone()));
    }
    if a.value != b.value {
        if is_field(b.role) {
            add(Event::TextChanged);
        }
        add(if a.password || b.password { Event::Secret } else { Event::Value(a.value.clone().unwrap_or_default(), b.value.clone().unwrap_or_default()) });
    }
    if let (Some(x), Some(y)) = (a.range, b.range)
        && x.0 != y.0
    {
        add(Event::Range(x.0, y.0));
    }
    if let (Some(x), Some(y)) = (a.checked, b.checked)
        && x != y
        && b.role != Role::Radio
    {
        add(Event::Checked(x, y));
    }
    if a.expanded != b.expanded {
        add(Event::Expanded(a.expanded, b.expanded));
    }
    if a.disabled != b.disabled {
        add(Event::Enabled(!b.disabled));
    }
    if a.invalid != b.invalid {
        add(Event::Invalid(b.invalid));
    }
    if a.description != b.description {
        add(Event::Description(a.description.clone(), b.description.clone()));
    }
    if a.sorted != b.sorted {
        add(Event::Sorted(a.sorted, b.sorted));
    }
}

/// The state the clients are told from now on.
pub fn read(shared: &Shared) -> Option<Told> {
    let (host, snap) = (shared.host()?, shared.snap()?);
    let focus = snap.focus().filter(|_| host.active()).map(|i| &snap.entries[i]);
    let key = focus.and_then(|e| e.key);
    let text = snap.entries.iter().rev().find(|e| e.focused && is_field(e.access.role)).and_then(|e| e.key).filter(|k| k.1.is_none());
    let text = text.and_then(|k| Some((k, host.text(k.0)?)));
    Some(Told { snap, focus: key, text })
}

/// Tells the clients what changed since `told`, and keeps the new state there.
/// Nothing is borrowed while a client may be called.
pub fn tell(shared: &Rc<Shared>, told: &RefCell<Option<Told>>) {
    let core = shared.loaded().and_then(|a| Some((a, a.uia?)));
    let legacy = shared.mode == crate::Mode::Msaa || shared.api.get().is_some_and(|a| a.is_none_or(|a| a.uia.is_none()));
    // SAFETY: no parameters.
    let listening = core.is_some_and(|(_, c)| unsafe { (c.listening)() } != 0);
    let hooks = if legacy { shared.user().filter(|u| u.notify.is_some()) } else { None };
    // SAFETY: only asks; 0x8005 is `EVENT_OBJECT_FOCUS`.
    let hooks = hooks.filter(|u| u.hooked.is_none_or(|f| unsafe { f(0x8005) } != 0));
    if core.is_none() && hooks.is_none() {
        *told.borrow_mut() = None;
        return;
    }
    let Some(mut new) = read(shared) else { return };
    let old = told.borrow_mut().take();
    // kept also while nobody listens: the first change after somebody starts to
    // is then told
    let events = match &old {
        Some(old) if listening || hooks.is_some() => compare(old, &new),
        Some(_) => {
            new.focus = None;
            Vec::new()
        }
        // the first time, only where the focus is
        None => new.focus.map(|k| (Some(k), Event::Focus)).into_iter().collect(),
    };
    *told.borrow_mut() = Some(new);
    for (key, event) in events {
        if let Some((api, core)) = core.filter(|_| listening) {
            let p = element(shared, api, key);
            uia(shared, api, core, p, event);
            // SAFETY: the reference made above.
            unsafe { release(p) };
        } else if let Some(notify) = hooks.and_then(|u| u.notify) {
            for code in win_events(&event) {
                let id = key.map_or(0, |k| shared.child_id(k));
                // SAFETY: plain values; the window is ours.
                unsafe { notify(*code, shared.window, msaa::CLIENT_OBJECT, id) };
            }
        }
    }
}

fn uia(shared: &Shared, api: crate::Api, core: crate::com::UiaCore, p: This, event: Event) {
    let aut = api.aut;
    // SAFETY, for the calls below: `p` is a provider held by the caller, and the
    // variants and strings live until after the call.
    let raise = |id: i32| unsafe { (core.raise)(p, id) };
    let change = |id: i32, old: Variant, new: Variant| {
        unsafe { (core.raise_property)(p, id, old, new) };
        for v in [old, new] {
            aut.free(v);
        }
    };
    let open = |v: Option<bool>| Variant::int(v.map_or(3, i32::from));
    let checked = |c: Checked| {
        Variant::int(match c {
            Checked::Off => 0,
            Checked::On => 1,
            Checked::Mixed => 2,
        })
    };
    let place = |r: Rect| {
        let r = shared.host().map_or(r, |h| h.to_screen(r));
        Variant::pointer(VT_R8 | VT_ARRAY, aut.doubles(&[r[0], r[1], r[2] - r[0], r[3] - r[1]].map(f64::from)))
    };
    match event {
        // `StructureChangeType_ChildrenInvalidated`
        Event::Children => _ = unsafe { (core.raise_structure)(p, 2, null_mut(), 0) },
        Event::MenuOpened => _ = raise(20003),
        Event::MenuClosed => _ = raise(20007),
        Event::WindowOpened => _ = raise(20016),
        Event::WindowClosed => _ = raise(20017),
        Event::Name(a, b) => change(30005, aut.text(&a), aut.text(&b)),
        Event::Value(a, b) => change(30045, aut.text(&a), aut.text(&b)),
        Event::Secret => change(30045, Variant::EMPTY, Variant::EMPTY),
        Event::Range(a, b) => change(30047, Variant::double(a.into()), Variant::double(b.into())),
        Event::Checked(a, b) => change(30086, checked(a), checked(b)),
        Event::Expanded(a, b) => change(30070, open(a), open(b)),
        Event::Enabled(on) => change(30010, Variant::bool(!on), Variant::bool(on)),
        Event::Invalid(on) => change(30103, Variant::bool(on), Variant::bool(!on)),
        Event::Description(a, b) => change(30013, aut.text(&a), aut.text(&b)),
        Event::Sorted(a, b) => change(30026, aut.text(order(a)), aut.text(order(b))),
        Event::Offscreen(on) => change(30022, Variant::bool(!on), Variant::bool(on)),
        Event::Place(a, b) => change(30001, place(a), place(b)),
        Event::Selected => _ = raise(20012),
        Event::Added => _ = raise(20010),
        Event::Removed => _ = raise(20011),
        Event::TextChanged => _ = raise(20015),
        Event::TextSelection => _ = raise(20014),
        Event::Focus => _ = raise(20005),
        Event::Live(how, text) => match core.notify {
            // one or the other: both would say it twice
            Some(notify) if !text.is_empty() => {
                let (text, id) = (aut.string(&text), aut.string("uui-live"));
                // `NotificationKind_Other`; an assertive one is
                // `ImportantAll`, a polite one `All`
                unsafe { notify(p, 4, if how == Live::Assertive { 0 } else { 2 }, text, id) };
                for s in [text, id] {
                    unsafe { (aut.free_string)(s) };
                }
            }
            _ => _ = raise(20024),
        },
    }
}

/// The same meaning in MSAA.
fn win_events(event: &Event) -> &'static [u32] {
    match event {
        Event::Children => &[0x8004],
        Event::MenuOpened => &[0x0006],
        Event::MenuClosed => &[0x0007],
        Event::WindowOpened => &[0x0010],
        Event::WindowClosed => &[0x0011],
        Event::Name(..) => &[0x800C],
        Event::Value(..) | Event::Secret | Event::Range(..) => &[0x800E],
        Event::Checked(..) | Event::Expanded(..) | Event::Enabled(_) | Event::Invalid(_) | Event::Offscreen(_) => &[0x800A],
        Event::Description(..) | Event::Sorted(..) => &[0x800D],
        Event::Place(..) => &[0x800B],
        Event::Selected => &[0x8006],
        Event::Added => &[0x8007],
        Event::Removed => &[0x8008],
        Event::TextChanged => &[],
        Event::TextSelection => &[0x8014],
        Event::Live(Live::Polite, _) => &[0x8019],
        Event::Live(Live::Assertive, _) => &[0x0002, 0x8019],
        Event::Focus => &[0x8005],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::boxed::Box;
    use alloc::vec;
    use uui_core::{AccessNode, Flow, NodeId};
    use uui_testkit::Plain;

    fn id() -> NodeId {
        let plain = || Box::new(Plain::default());
        uui_testkit::ui(plain(), plain(), (100, 100), Flow { gap: 0 }).root()
    }

    fn told(nodes: Vec<AccessNode>) -> Told {
        let snap = Rc::new(Snap::new(nodes, (100, 100), true, true));
        let focus = snap.focus().and_then(|i| snap.entries[i].key);
        Told { snap, focus, text: None }
    }

    fn node(id: NodeId, item: Option<usize>, access: Access) -> AccessNode {
        let y = item.map_or(0, |i| i as i32 * 10);
        AccessNode { id, item, depth: item.is_some().into(), rect: [0, y, 90, item.map_or(100, |_| y + 10)], focused: false, access }
    }

    /// Two rows of `total` in view, with these chosen.
    fn list(id: NodeId, many: bool, total: u32, chosen: [bool; 2]) -> Told {
        let mut nodes = vec![node(id, None, Access { multiselect: many, ..Access::new(Role::List, "") })];
        for (i, on) in chosen.into_iter().enumerate() {
            nodes.push(node(id, Some(i), Access { selected: Some(on), position: Some((i as u32 + 1, total)), ..Access::new(Role::ListItem, "") }));
        }
        told(nodes)
    }

    #[test]
    fn choice() {
        let id = id();
        let from = |many, total, a, b| {
            let all = compare(&list(id, many, total, a), &list(id, many, total, b));
            all.into_iter().map(|(k, e)| (k.unwrap().1.unwrap(), e)).collect::<Vec<_>>()
        };
        use Event::*;
        for many in [false, true] {
            assert_eq!(from(many, 2, [true, false], [false, true]), [(1, Selected)]);
            assert_eq!(from(many, 2, [true, false], [false, false]), [(0, Removed)]);
        }
        assert_eq!(from(true, 2, [true, false], [true, true]), [(1, Added)]);
        assert_eq!(from(true, 2, [true, true], [false, true]), [(1, Selected)]);
        // others may be chosen out of view
        assert_eq!(from(true, 9, [false, false], [false, true]), [(1, Added)]);
        assert_eq!(from(true, 9, [true, true], [false, true]), [(0, Removed)]);
        assert_eq!(from(true, 9, [true, false], [false, true]), [(1, Selected)]);
    }

    #[test]
    fn password() {
        let id = id();
        let field = |text: &str| told(vec![node(id, None, Access { password: true, value: Some(text.into()), ..Access::new(Role::TextField, "") })]);
        let (a, b) = (field("abc"), field("••••"));
        assert_eq!(a.snap.entries[1].access.value.as_deref(), Some("•••"));
        assert_eq!(compare(&a, &b), [(Some((id, None)), Event::TextChanged), (Some((id, None)), Event::Secret)]);
    }

    #[test]
    fn order_and_place() {
        let id = id();
        let head = |up, y| {
            let mut n = node(id, None, Access { sorted: Some(up), ..Access::new(Role::ColumnHeader, "") });
            (n.rect, n.focused) = ([0, y, 90, y + 10], true);
            told(vec![n])
        };
        let key = Some((id, None));
        assert_eq!(compare(&head(true, 0), &head(false, 0)), [(key, Event::Sorted(Some(true), Some(false)))]);
        assert_eq!(compare(&head(true, 0), &head(true, 20)), [(key, Event::Place([0, 0, 90, 10], [0, 20, 90, 30]))]);
        assert_eq!(compare(&head(true, 0), &head(true, 200)), [(key, Event::Offscreen(true)), (key, Event::Place([0, 0, 90, 10], [0, 200, 90, 210]))]);
    }

    /// A folded branch is inside its item only where a client looks for it.
    #[test]
    fn levels() {
        let id = id();
        let nodes = |levels: &[u32]| {
            let items = levels.iter().enumerate().map(|(i, l)| node(id, Some(i), Access { level: Some(*l), ..Access::new(Role::TreeItem, "") }));
            core::iter::once(node(id, None, Access::new(Role::Tree, ""))).chain(items).collect::<Vec<_>>()
        };
        let parents = |levels: &[u32], nested| Snap::new(nodes(levels), (100, 100), nested, true).entries[2..].iter().map(|e| e.parent).collect::<Vec<_>>();
        // the entries: the window, the tree, the items
        assert_eq!(parents(&[1, 2, 3, 3, 2, 1], true), [1, 2, 3, 3, 2, 1]);
        assert_eq!(parents(&[3, 2, 3], true), [1, 1, 3]);
        assert_eq!(parents(&[1, 2, 3], false), [1, 1, 1]);
    }

    #[test]
    fn navigation() {
        let id = id();
        let of = |role| {
            let link = |i, on| node(id, Some(i), Access { selected: Some(on), current: on, ..Access::new(Role::Link, "") });
            Snap::new(vec![node(id, None, Access::new(role, "")), link(0, false), link(1, true)], (100, 100), true, true)
        };
        let s = of(Role::Navigation);
        assert_eq!((s.entries[1].access.role, s.entries[2].access.role), (Role::List, Role::ListItem));
        assert_eq!(s.chosen(1), [3]);
        assert_eq!(of(Role::ToolBar).entries[2].access.role, Role::Link);
    }
}
