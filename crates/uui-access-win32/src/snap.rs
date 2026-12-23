// SPDX-License-Identifier: MPL-2.0

//! The accessibility tree at one moment, with the window as its root.

use alloc::string::String;
use alloc::vec::Vec;
use core::hash::{Hash, Hasher};

use uui_core::{Access, AccessNode, NodeId, Popup, Rect, Role};

/// A component, or one of its items.
pub type Key = (NodeId, Option<usize>);

pub struct Entry {
    /// `None` is the window.
    pub key: Option<Key>,
    pub parent: usize,
    /// First node of its layer; 0 in the window.
    pub layer: usize,
    pub rect: Rect,
    pub focused: bool,
    pub access: Access,
}

pub struct Snap {
    /// In reading order; the first one is the window.
    pub entries: Vec<Entry>,
    /// The component that is the window itself.
    frame: Option<NodeId>,
}

/// The two numbers inside a [`NodeId`], which only its `Hash` gives.
struct Bits(u64);

impl Hasher for Bits {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        bytes.iter().for_each(|b| self.0 = self.0.rotate_left(8) ^ u64::from(*b));
    }
    fn write_u32(&mut self, v: u32) {
        self.0 = self.0 << 32 | u64::from(v);
    }
}

/// A number for a node, the same as long as the node lives and of no other.
pub fn number(id: NodeId) -> u64 {
    let mut bits = Bits(0);
    id.hash(&mut bits);
    bits.finish()
}

/// What a password shows of each character.
const BULLET: char = '•';

fn area(r: Rect) -> i64 {
    i64::from(r[2] - r[0]) * i64::from(r[3] - r[1])
}

pub fn cut(a: Rect, b: Rect) -> Rect {
    [a[0].max(b[0]), a[1].max(b[1]), a[2].min(b[2]), a[3].min(b[3])]
}

pub fn empty(r: Rect) -> bool {
    r[0] >= r[2] || r[1] >= r[3]
}

/// The tree item around one of a level, among those already in `tree`.
fn holder(entries: &[Entry], tree: usize, level: Option<u32>) -> usize {
    let mut at = entries.len() - 1;
    while at > tree {
        let a = &entries[at].access;
        if a.role == Role::TreeItem && a.level < level {
            return at;
        }
        at = entries[at].parent;
    }
    tree
}

impl Snap {
    /// `size` is that of the client area. A node that is the whole window, its
    /// frame, becomes the root: there is one window, not one inside another.
    ///
    /// With `nested`, the items of a tree are inside the one they belong to, as
    /// UI Automation wants. MSAA has them in one row, with the level as value.
    /// Without `window`, the root is only what holds the components.
    pub fn new(nodes: Vec<AccessNode>, size: (i32, i32), nested: bool, window: bool) -> Snap {
        let whole = [0, 0, size.0, size.1];
        let mut entries = Vec::with_capacity(nodes.len() + 1);
        entries.push(Entry { key: None, parent: 0, layer: 0, rect: whole, focused: false, access: Access { role: if window { Role::Window } else { Role::None }, ..Access::default() } });
        // the open nodes, by depth
        let mut path: Vec<usize> = Vec::new();
        let mut frame = None;
        for (i, n) in nodes.into_iter().enumerate() {
            path.truncate(n.depth);
            if i == 0 && n.access.role == Role::Window && n.rect == whole {
                entries[0].access = Access { role: Role::Window, ..n.access };
                path.push(0);
                frame = Some(n.id);
                continue;
            }
            let at = entries.len();
            let mut parent = path.last().copied().unwrap_or(0);
            let mut access = n.access;
            if nested && access.role == Role::TreeItem {
                parent = holder(&entries, parent, access.level);
            }
            if access.password
                && let Some(text) = access.value.as_mut().filter(|t| t.chars().any(|c| c != BULLET))
            {
                // whatever the component gave, no password goes to a client
                *text = text.chars().map(|_| BULLET).collect::<String>();
            }
            let place = entries[parent].access.role;
            if access.role == Role::Link && access.selected.is_some() && matches!(place, Role::Navigation | Role::List) {
                // Windows has no state for the current page of a navigation:
                // it is the chosen item of a list
                entries[parent].access.role = Role::List;
                access.role = Role::ListItem;
            }
            let layer = if parent == 0 && (frame.is_none() || n.depth == 0) { at } else { entries[parent].layer };
            entries.push(Entry { key: Some((n.id, n.item)), parent, layer, rect: n.rect, focused: n.focused, access });
            path.push(at);
        }
        Snap { entries, frame }
    }

    pub fn find(&self, key: Option<Key>) -> Option<usize> {
        self.entries.iter().position(|e| e.key == key)
    }

    pub fn children(&self, at: usize) -> impl DoubleEndedIterator<Item = usize> {
        (at + 1..self.entries.len()).filter(move |i| self.entries[*i].parent == at)
    }

    /// The next or the previous node with the same parent.
    pub fn sibling(&self, at: usize, back: bool) -> Option<usize> {
        if at == 0 {
            return None;
        }
        let same = |i: &usize| self.entries[*i].parent == self.entries[at].parent;
        if back { (1..at).rev().find(same) } else { (at + 1..self.entries.len()).find(same) }
    }

    /// What shows of a node inside the nodes around it.
    pub fn visible(&self, at: usize) -> Rect {
        let (mut r, mut i) = (self.entries[at].rect, at);
        while i != 0 {
            i = self.entries[i].parent;
            // a branch of a tree is beside its item, not inside its rectangle
            if self.entries[i].access.role != Role::TreeItem {
                r = cut(r, self.entries[i].rect);
            }
        }
        r
    }

    /// Where a node is told to be: what is scrolled away keeps its place.
    pub fn place(&self, at: usize) -> Rect {
        let seen = self.visible(at);
        if empty(seen) { self.entries[at].rect } else { seen }
    }

    /// The node under a point: in the topmost layer there, the smallest one.
    pub fn at_point(&self, x: i32, y: i32) -> usize {
        let holds = |r: Rect| x >= r[0] && x < r[2] && y >= r[1] && y < r[3];
        let mut best: Option<usize> = None;
        for i in (1..self.entries.len()).rev().filter(|i| holds(self.visible(*i))) {
            let e = &self.entries[i];
            if best.is_none_or(|b| self.entries[b].layer == e.layer && area(e.rect) < area(self.entries[b].rect)) {
                best = Some(i);
            }
        }
        // nothing below a modal layer answers
        let modal = (1..self.entries.len()).rev().find(|i| self.entries[*i].access.modal).map_or(0, |i| self.entries[i].layer);
        best.filter(|b| self.entries[*b].layer >= modal).unwrap_or(0)
    }

    /// The node with the keyboard focus. While a list is open under a select,
    /// it is the current option: the select keeps the focus, but the option is
    /// what the arrow keys move.
    pub fn focus(&self) -> Option<usize> {
        let at = self.entries.iter().rposition(|e| e.focused)?;
        Some(self.popup_choice(at).unwrap_or(at))
    }

    fn popup_choice(&self, at: usize) -> Option<usize> {
        let a = &self.entries[at].access;
        if a.role != Role::ComboBox || a.expanded != Some(true) {
            return None;
        }
        let list = self.popup_of(at)?;
        let active = self.entries[list].access.active_item?;
        self.children(list).find(|i| self.entries[*i].key.is_some_and(|k| k.1 == Some(active)))
    }

    /// The list or menu an open component shows: the last layer.
    pub fn popup_of(&self, at: usize) -> Option<usize> {
        if self.entries[at].access.expanded != Some(true) {
            return None;
        }
        let roles = [Role::List, Role::Menu, Role::Grid, Role::Dialog];
        (at + 1..self.entries.len()).rev().find(|i| self.entries[*i].layer == *i && roles.contains(&self.entries[*i].access.role))
    }

    /// Position, from 1, and total: what the component told, or the count of
    /// what it shows, which is then all of it.
    pub fn position(&self, at: usize) -> Option<(u32, u32)> {
        let e = &self.entries[at];
        if e.access.position.is_some() {
            return e.access.position;
        }
        if !matches!(e.access.role, Role::ListItem | Role::TreeItem | Role::Tab | Role::MenuItem | Role::Radio) {
            return None;
        }
        // the items of a tree are in one row, told apart by their level
        let level = e.access.level;
        let run = |v: &mut dyn Iterator<Item = usize>| {
            v.filter(|i| self.entries[*i].access.role == e.access.role)
                .take_while(|i| level.is_none() || self.entries[*i].access.level >= level)
                .filter(|i| self.entries[*i].access.level == level)
                .count() as u32
        };
        let before = run(&mut self.children(e.parent).rev().skip_while(|i| *i >= at));
        let after = run(&mut self.children(e.parent).skip_while(|i| *i <= at));
        Some((before + 1, before + 1 + after))
    }

    pub fn is_selectable(&self, at: usize) -> bool {
        let a = &self.entries[at].access;
        a.selected.is_some() || a.role == Role::Radio
    }

    pub fn is_selected(&self, at: usize) -> bool {
        let a = &self.entries[at].access;
        a.selected == Some(true) || (a.role == Role::Radio && a.checked == Some(uui_core::Checked::On))
    }

    /// The component whose items are chosen: the parent of the item, or the
    /// table of a cell.
    pub fn selection_container(&self, at: usize) -> Option<usize> {
        if !self.is_selectable(at) {
            return None;
        }
        let mut up = self.entries[at].parent;
        while matches!(self.entries[up].access.role, Role::Row | Role::TreeItem) {
            up = self.entries[up].parent;
        }
        (up != 0).then_some(up)
    }

    /// Items of a component that can be chosen.
    pub fn choices(&self, at: usize) -> Vec<usize> {
        (at + 1..self.entries.len()).take_while(|i| self.inside(*i, at)).filter(|i| self.selection_container(*i) == Some(at)).collect()
    }

    /// The chosen items of a component.
    pub fn chosen(&self, at: usize) -> Vec<usize> {
        self.choices(at).into_iter().filter(|i| self.is_selected(*i)).collect()
    }

    /// All the items of a component are here, none scrolled away.
    pub fn whole(&self, at: usize) -> bool {
        let all = self.choices(at);
        all.first().and_then(|i| self.position(*i)).is_some_and(|p| p.1 as usize == all.len())
    }

    /// Choosing the item alone would change nothing. With several chosen, the
    /// others would go.
    pub fn is_settled(&self, at: usize) -> bool {
        self.is_selected(at) && self.selection_container(at).is_none_or(|c| !self.entries[c].access.multiselect)
    }

    pub fn inside(&self, mut at: usize, ancestor: usize) -> bool {
        while at > ancestor {
            at = self.entries[at].parent;
        }
        at == ancestor
    }

    /// The table a row or a cell is in.
    pub fn table_of(&self, at: usize) -> Option<usize> {
        let mut i = at;
        while i != 0 {
            i = self.entries[i].parent;
            if self.is_table(i) {
                return Some(i);
            }
        }
        None
    }

    /// Rows and columns are known only when the component tells them.
    pub fn is_table(&self, at: usize) -> bool {
        let a = &self.entries[at].access;
        matches!(a.role, Role::Table | Role::Grid) && a.cell.is_some()
    }

    /// A cell by row and column, from 1; row 0 is the header.
    pub fn cell(&self, table: usize, row: u32, column: u32) -> Option<usize> {
        (table + 1..self.entries.len()).take_while(|i| self.inside(*i, table)).find(|i| {
            let a = &self.entries[*i].access;
            a.cell == Some((row, column)) && a.role != Role::Row
        })
    }

    /// Something opens from it: open or not.
    pub fn expands(&self, at: usize) -> Option<bool> {
        let a = &self.entries[at].access;
        a.expanded.or(a.popup.map(|_: Popup| false))
    }

    /// It can take the focus. The tree does not say it, so it follows from the
    /// role.
    pub fn focusable(&self, at: usize) -> bool {
        let e = &self.entries[at];
        // the window buttons never take it
        if e.key.is_some_and(|k| k.1.is_some() && Some(k.0) == self.frame) {
            return false;
        }
        // a cell of a table where nothing is chosen is only read
        e.focused
            || (!e.access.disabled && self.is_selectable(at))
            || (!e.access.disabled
                && matches!(
                    e.access.role,
                    Role::Button | Role::CheckBox | Role::Radio | Role::Switch | Role::Slider | Role::TextField | Role::SearchField | Role::ComboBox | Role::List
                        | Role::ListItem | Role::Tree | Role::TreeItem | Role::TabList | Role::Tab | Role::MenuBar | Role::Menu | Role::MenuItem | Role::ToolBar
                        | Role::Grid | Role::ColumnHeader | Role::SpinButton | Role::Link
                ))
    }
}
