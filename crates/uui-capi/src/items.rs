// SPDX-License-Identifier: MPL-2.0

//! Items as text: records separated by U+001E and fields by U+001F. A wrapper in
//! any language can build it, and there is no structure to keep in step.

use uui_controls::{Icon, ListItem};
use uui_core::Align;
use uui_lists::{Column, TreeNode};
use uui_navigation::{Menu, NavItem, TabItem, TaskGroup, TaskItem, ToolItem};
use uui_overlays::MenuEntry;

pub const FIELD: char = '\u{1F}';
pub const RECORD: char = '\u{1E}';

pub const DISABLED: u32 = 1;
pub const SEPARATOR: u32 = 2;
pub const CHECKABLE: u32 = 4;
pub const CHECKED: u32 = 8;
pub const EXPANDED: u32 = 16;
pub const STRONG: u32 = 32;
pub const NOT_SORTABLE: u32 = 64;
pub const ALIGN_END: u32 = 128;
pub const ALIGN_CENTRE: u32 = 256;
pub const SHOW_TEXT: u32 = 512;
pub const FOLDS: u32 = 1024;

/// An item. The fields left out at the end are empty.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Item<'a> {
    pub text: &'a str,
    /// Second line.
    pub detail: &'a str,
    /// At the end of the line; the shortcut of a menu entry.
    pub trailing: &'a str,
    /// Third line.
    pub third: &'a str,
    /// Number told when it is chosen.
    pub id: i32,
    /// Depth: an item belongs to the last one before it with a lower one.
    pub level: u32,
    pub icon: Option<Icon>,
    pub flags: u32,
    pub width: Option<i32>,
    /// Words over the first line.
    pub over: &'a str,
    /// Someone whose initials show.
    pub person: &'a str,
    /// A button at the end, with its name.
    pub action: Option<Icon>,
    pub action_name: &'a str,
}

impl Item<'_> {
    pub fn has(&self, flag: u32) -> bool {
        self.flags & flag != 0
    }
}

pub fn icon(number: i32) -> Option<Icon> {
    Icon::ALL.get(usize::try_from(number).ok()?.checked_sub(1)?).copied()
}

pub fn records(text: &str) -> impl Iterator<Item = &str> {
    text.split(RECORD).filter(move |_| !text.is_empty())
}

pub fn fields(record: &str) -> impl Iterator<Item = &str> {
    record.split(FIELD)
}

pub fn items(text: &str) -> Vec<Item<'_>> {
    records(text)
        .map(|record| {
            let mut f = fields(record);
            let mut next = || f.next().unwrap_or("");
            Item {
                text: next(),
                detail: next(),
                trailing: next(),
                third: next(),
                id: next().parse().unwrap_or(0),
                level: next().parse().unwrap_or(0),
                icon: icon(next().parse().unwrap_or(0)),
                flags: next().parse().unwrap_or(0),
                width: next().parse().ok(),
                over: next(),
                person: next(),
                action: icon(next().parse().unwrap_or(0)),
                action_name: next(),
            }
        })
        .collect()
}

/// Numbers separated as fields.
pub fn numbers(text: &str) -> Vec<usize> {
    fields(text).filter_map(|n| n.parse().ok()).collect()
}

pub fn write_numbers<T: ToString>(numbers: impl IntoIterator<Item = T>) -> String {
    numbers.into_iter().map(|n| n.to_string()).collect::<Vec<_>>().join("\u{1F}")
}

pub fn rows(text: &str) -> Vec<ListItem> {
    items(text)
        .iter()
        .enumerate()
        .map(|(n, i)| {
            let mut row = ListItem::new(i.text).enabled(!i.has(DISABLED));
            row.icon = i.icon;
            row.strong = i.has(STRONG);
            if !i.detail.is_empty() {
                row = row.secondary(i.detail);
            }
            if !i.trailing.is_empty() {
                row = row.trailing(i.trailing);
            }
            if !i.over.is_empty() {
                row = row.overline(i.over);
            }
            if !i.person.is_empty() {
                row = row.person(i.person);
            }
            if let Some(icon) = i.action {
                row = row.action(icon, i.action_name, n as u32);
            }
            if !i.third.is_empty() {
                row = row.tertiary(None, i.third);
            }
            row
        })
        .collect()
}

pub fn labels(text: &str) -> Vec<&str> {
    items(text).into_iter().map(|i| i.text).collect()
}

pub fn columns(text: &str) -> Vec<Column> {
    items(text)
        .iter()
        .map(|i| {
            let align = if i.has(ALIGN_END) { Align::End } else if i.has(ALIGN_CENTRE) { Align::Centre } else { Align::Start };
            Column::new(i.text, i.width.unwrap_or(120)).align(align).sortable(!i.has(NOT_SORTABLE))
        })
        .collect()
}

pub fn cells(text: &str) -> Vec<Vec<String>> {
    records(text).map(|r| fields(r).map(String::from).collect()).collect()
}

/// Deepest level of items one inside the other, and of components. What walks
/// them calls itself once for each level, on a stack that belongs to the program.
pub const DEEPEST: usize = 100;

/// How many levels the items make.
pub fn depth(text: &str) -> usize {
    let mut open: Vec<u32> = Vec::new();
    let mut most = 0;
    for item in items(text) {
        while open.last().is_some_and(|level| *level >= item.level) {
            open.pop();
        }
        open.push(item.level);
        most = most.max(open.len());
    }
    most
}

/// Groups the items by level: each one is made of itself and of what is inside
/// it.
fn nested<T>(items: &[Item<'_>], make: &mut impl FnMut(&Item<'_>, Vec<T>) -> T) -> Vec<T> {
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(item) = items.get(at) {
        let inside = items[at + 1..].iter().take_while(|i| i.level > item.level).count();
        let below = nested(&items[at + 1..at + 1 + inside], make);
        out.push(make(item, below));
        at += 1 + inside;
    }
    out
}

pub fn tree(text: &str) -> Vec<TreeNode> {
    nested(&items(text), &mut |i, children| TreeNode { id: i.id.cast_unsigned(), label: i.text.into(), icon: i.icon, children, expanded: i.has(EXPANDED) })
}

pub fn menu(text: &str) -> Vec<MenuEntry> {
    entries(&items(text))
}

fn entries(items: &[Item<'_>]) -> Vec<MenuEntry> {
    nested(items, &mut |i, below| {
        if i.has(SEPARATOR) {
            return MenuEntry::separator();
        }
        let mut entry = MenuEntry::new(i.id.cast_unsigned(), i.text).enabled(!i.has(DISABLED)).submenu(below);
        entry.icon = i.icon;
        if !i.trailing.is_empty() {
            entry = entry.shortcut(i.trailing);
        }
        if i.has(CHECKABLE | CHECKED) {
            entry = entry.checked(i.has(CHECKED));
        }
        entry
    })
}

pub fn menus(text: &str) -> Vec<Menu> {
    let all = items(text);
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(title) = all.get(at) {
        let inside = all[at + 1..].iter().take_while(|i| i.level > title.level).count();
        out.push(Menu::new(title.text, entries(&all[at + 1..at + 1 + inside])));
        at += 1 + inside;
    }
    out
}

pub fn tabs(text: &str) -> Vec<TabItem> {
    items(text).iter().map(|i| TabItem { label: i.text.into(), icon: i.icon, enabled: !i.has(DISABLED), waits: false, color: None }).collect()
}

pub fn tools(text: &str) -> Vec<ToolItem> {
    items(text)
        .iter()
        .map(|i| {
            if i.has(SEPARATOR) {
                return ToolItem::separator();
            }
            let command = i.id.cast_unsigned();
            let mut tool = match i.icon {
                Some(icon) => ToolItem::new(command, icon, i.text),
                None => ToolItem::labelled(command, i.text),
            };
            tool.text |= i.has(SHOW_TEXT);
            tool.checked = i.has(CHECKABLE | CHECKED).then_some(i.has(CHECKED));
            tool.enabled(!i.has(DISABLED))
        })
        .collect()
}

/// The badge is the second line, and the count the text at the end.
pub fn places(text: &str) -> Vec<NavItem> {
    items(text)
        .iter()
        .map(|i| {
            let mut item = if i.has(SEPARATOR) { NavItem::section(i.text) } else { NavItem::new(i.icon.unwrap_or(Icon::Folder), i.text) };
            item = item.level(i.level.min(255) as u8).enabled(!i.has(DISABLED));
            if !i.detail.is_empty() {
                item = item.badge(i.detail);
            }
            if !i.trailing.is_empty() {
                item = item.count(i.trailing);
            }
            if i.has(FOLDS | EXPANDED) { item.expanded(i.has(EXPANDED)) } else { item }
        })
        .collect()
}

pub fn tasks(text: &str) -> Vec<TaskGroup> {
    let mut out: Vec<TaskGroup> = Vec::new();
    for i in items(text) {
        match out.last_mut().filter(|_| i.level > 0) {
            Some(group) => {
                let mut task = TaskItem::new(i.id.cast_unsigned(), i.text);
                task.icon = i.icon;
                group.items.push(task);
            }
            None => out.push(TaskGroup::new(i.text, Vec::new()).open(!i.has(FOLDS) || i.has(EXPANDED))),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_and_fields() {
        assert!(items("").is_empty());
        let all = items("One\u{1E}Two\u{1F}second\u{1F}end\u{1F}\u{1F}7\u{1F}1\u{1F}1\u{1F}33\u{1F}80\u{1E}");
        assert_eq!(all.len(), 3);
        assert_eq!(all[0], Item { text: "One", ..Item::default() });
        assert_eq!(all[1], Item { text: "Two", detail: "second", trailing: "end", id: 7, level: 1, icon: Some(Icon::ALL[0]), flags: 33, width: Some(80), ..Item::default() });
        assert_eq!(all[2].text, "");
        assert_eq!(numbers("3\u{1F}5\u{1F}x"), [3, 5]);
        assert_eq!(write_numbers([3, 5]), "3\u{1F}5");
    }

    #[test]
    fn levels_make_a_tree() {
        let line = |text: &str, id, level| format!("{text}\u{1F}\u{1F}\u{1F}\u{1F}{id}\u{1F}{level}");
        // the first level may be any, and one may be skipped
        let all = [line("a", 1, 0), line("b", 2, 1), line("c", 3, 3), line("d", 4, 1), line("e", 5, 0)].join("\u{1E}");
        assert_eq!(depth(&all), 3);
        let t = tree(&all);
        assert_eq!(t.iter().map(|n| n.id).collect::<Vec<_>>(), [1, 5]);
        assert_eq!(t[0].children.iter().map(|n| n.id).collect::<Vec<_>>(), [2, 4]);
        assert_eq!(t[0].children[0].children[0].id, 3);
        let m = menus(&all);
        assert_eq!((m.len(), m[0].entries.len(), m[0].entries[0].submenu.len()), (2, 2, 1));
    }
}
