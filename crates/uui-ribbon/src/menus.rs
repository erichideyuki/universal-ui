// SPDX-License-Identifier: MPL-2.0

//! The menus that are made of what the app declared: that of a tab over the toolbars, that of the toolbars, and that
//! of the tabs that do not fit.

use alloc::boxed::Box;
use alloc::format;
use alloc::rc::Rc;
use alloc::vec::Vec;

use uui_core::*;
use uui_overlays::MenuEntry;

use crate::model::{Opening, Opens, ToolIcon, ToolKind};
use crate::popup::Frame;
use crate::ribbon::{Act, Shared};
use crate::tools::At;

/// Most commands of a group that are written in line in the menu of its tab.
const IN_LINE: usize = 5;

/// The entry of a tool.
fn entry(shared: &Rc<Shared>, at: At) -> Vec<MenuEntry> {
    let t = shared.tool(at);
    let state = shared.state(t.command);
    let mut e = MenuEntry::new(t.command, &t.label).enabled(state.enabled);
    match t.icon {
        ToolIcon::Icon(i) => e = e.icon(i),
        ToolIcon::Drawing(d) => e = e.drawing(d),
    }
    if let Some(s) = &t.shortcut {
        e = e.shortcut(s);
    }
    match &t.kind {
        ToolKind::Separator => e = MenuEntry::separator(),
        ToolKind::Toggle | ToolKind::Check | ToolKind::Radio(_) => e = e.checked(state.on),
        ToolKind::Drop(Opens::Menu(entries)) => e = e.submenu(shared.checked_entries(entries)),
        ToolKind::Split(Opens::Menu(entries)) => {
            // the button half is in there too
            let mut all = alloc::vec![e.clone(), MenuEntry::separator()];
            all.extend(shared.checked_entries(entries));
            e = e.submenu(all);
        }
        ToolKind::Drop(Opens::Own(own)) | ToolKind::Split(Opens::Own(own)) => {
            let (own, name) = (own.clone(), t.label.clone());
            e = e.content(move || (Box::new(Frame::new(&name)) as Box<dyn Widget>, alloc::vec![own()]));
        }
        ToolKind::Drop(Opens::List(c)) | ToolKind::Split(Opens::List(c)) | ToolKind::Box(c) | ToolKind::Gallery(c) => {
            let (shared, mut c, first) = (shared.clone(), c.clone(), shared.choose_command(at));
            if matches!(t.kind, ToolKind::Split(_)) {
                c.actions.push(MenuEntry::new(t.command, &t.label));
            }
            e = e.content(move || (Box::new(shared.list(at, &c).commands(first)) as Box<dyn Widget>, Vec::new()));
        }
        ToolKind::Button => {}
    }
    alloc::vec![e]
}

fn settings(shared: &Shared, env: &Env, g: usize) -> Option<MenuEntry> {
    let group = shared.group(g);
    group.settings.map(|c| MenuEntry::new(c, &format!("{}: {}…", group.label, env.words.settings)).enabled(shared.state(c).enabled))
}

/// The menu of a tab over the toolbars.
pub(crate) fn tab_menu(shared: &Rc<Shared>, env: &Env, tab: usize) -> Vec<MenuEntry> {
    let t = &shared.tabs[tab];
    if !t.menu.is_empty() || !matches!(t.what, Opening::Groups(_)) {
        return shared.checked_entries(&t.menu);
    }
    let mut out = Vec::new();
    let mut before_small = false;
    for (n, g) in shared.groups_of(tab).enumerate() {
        let group = shared.group(g);
        let commands = group.tools.iter().filter(|t| !t.is_separator()).count();
        let small = commands <= IN_LINE;
        if n > 0 && (small || before_small) {
            out.push(MenuEntry::separator());
        }
        before_small = small;
        let mut entries: Vec<MenuEntry> = (0..group.tools.len()).flat_map(|i| entry(shared, (g, i))).collect();
        if let Some(s) = settings(shared, env, g) {
            if !small {
                entries.push(MenuEntry::separator());
            }
            entries.push(s);
        }
        if small {
            out.extend(entries);
        } else {
            let mut e = MenuEntry::new(0, &group.label).submenu(entries);
            match group.icon {
                ToolIcon::Icon(i) => e = e.icon(i),
                ToolIcon::Drawing(d) => e = e.drawing(d),
            }
            out.push(e);
        }
    }
    out
}

/// The menu of the toolbars; `of` is the one it was asked over.
pub(crate) fn bars_menu(shared: &Shared, env: &Env, of: Option<usize>) -> Vec<MenuEntry> {
    let w = &env.words;
    let locked = shared.locked.get();
    let a = shared.arrangement.borrow();
    let mut out = Vec::new();
    if let Some(b) = of
        && let Some(place) = a.place(&shared.bars[b].id)
    {
        let loose = matches!(place, crate::place::Place::Loose(_));
        out.push(MenuEntry::new(Act::Flip(b).command(), if loose { &w.put_back } else { &w.let_loose }).enabled(!locked));
        out.push(MenuEntry::new(Act::HideBar(b).command(), &format!("{} {}", w.hide, shared.bars[b].label)));
        out.extend(shared.bars[b].groups.iter().filter_map(|g| settings(shared, env, *g)));
        out.push(MenuEntry::separator());
    }
    let line = |b: usize| {
        let bar = &shared.bars[b];
        let e = MenuEntry::new(Act::ShowBar(b).command(), &bar.label).checked(a.place(&bar.id).is_some()).stays();
        match shared.group(bar.groups[0]).icon {
            ToolIcon::Icon(i) => e.icon(i),
            ToolIcon::Drawing(d) => e.drawing(d),
        }
    };
    // by tab, when each group is a toolbar
    if shared.bars.iter().all(|b| b.groups.len() == 1) && shared.bars.len() == shared.groups.len() {
        for (t, tab) in shared.tabs.iter().enumerate() {
            if tab.groups_of().is_empty() {
                continue;
            }
            let bars = (0..shared.bars.len()).filter(|b| shared.groups[shared.bars[*b].groups[0]].0 == t).map(line).collect();
            out.push(MenuEntry::new(0, &tab.label).submenu(bars));
        }
    } else {
        out.extend((0..shared.bars.len()).map(line));
    }
    out.push(MenuEntry::separator());
    out.push(MenuEntry::new(Act::Lock.command(), &w.lock_toolbars).checked(locked));
    out.push(MenuEntry::new(Act::First.command(), &w.first_arrangement));
    out.push(MenuEntry::separator());
    out.push(MenuEntry::new(Act::Form.command(), &w.show_ribbon).shortcut("Ctrl+F1"));
    out
}

/// The tabs that do not fit.
pub(crate) fn more_tabs(shared: &Shared) -> Vec<MenuEntry> {
    let seen = shared.geo.borrow().seen_tabs.clone();
    shared.tabs.iter().enumerate().filter(|(i, _)| !seen.get(*i).copied().unwrap_or(true)).map(|(i, t)| MenuEntry::new(Act::Tab(i).command(), &t.label)).collect()
}
