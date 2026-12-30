// SPDX-License-Identifier: MPL-2.0

//! The menus that are made of what the app declared: that of a tab over the toolbars, that of the toolbars, and that
//! of the tabs that do not fit.

use alloc::boxed::Box;
use alloc::format;
use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;

use uui_core::*;
use uui_overlays::MenuEntry;

use crate::model::{Opening, Opens, ToolIcon, ToolKind};
use crate::panel::Panel;
use crate::popup::Frame;
use crate::ribbon::{Act, Shared};
use crate::tools::{At, What};

/// Most commands of a group that are written in line in the menu of its tab.
const IN_LINE: usize = 5;

/// The entry with the icon of a tool or a group.
fn with_icon(e: MenuEntry, icon: ToolIcon) -> MenuEntry {
    match icon {
        ToolIcon::Icon(i) => e.icon(i),
        ToolIcon::Drawing(d) => e.drawing(d),
        ToolIcon::Glyph(c) => e.glyph(c),
    }
}

/// The entry of a tool.
fn entry(shared: &Rc<Shared>, at: At, more: &str) -> MenuEntry {
    let t = shared.tool(at);
    let state = shared.state(t.command);
    let label = t.label();
    let mut e = MenuEntry::new(t.command, &label).enabled(state.enabled);
    if !t.is_slot() {
        e = with_icon(e, t.icon);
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
            let main = if state.on { e.clone().checked(true) } else { e.clone() };
            let mut all = alloc::vec![main, MenuEntry::separator()];
            all.extend(shared.checked_entries(entries));
            e = e.submenu(all);
        }
        // asked for when it opens, and not before
        ToolKind::Drop(Opens::Live(live)) => {
            let (shared, live) = (shared.clone(), live.clone());
            e.command = shared.ask_command(at);
            e.beside = shared.menus_beside;
            e = e.live(Rc::new(move || shared.entries_now(&live)));
        }
        ToolKind::Split(Opens::Live(live)) => {
            let (shared, live, more) = (shared.clone(), live.clone(), t.menu_name.clone().unwrap_or_else(|| String::from(more)));
            let main = e.clone();
            if let Some(name) = &t.entry_name {
                e.label.clone_from(name);
            }
            e = e.live(Rc::new(move || {
                // as it is when this opens
                let state = shared.state(main.command);
                let main = main.clone().enabled(state.enabled);
                let mut all = alloc::vec![if state.on { main.checked(true) } else { main }, MenuEntry::separator()];
                let mut ours = all.len();
                match shared.entries_now(&live) {
                    // what the button does is in the menu too
                    Some(entries) if entries.iter().any(|e| !e.separator && e.label == all[0].label) => {
                        ours = 0;
                        all = entries;
                    }
                    Some(entries) => all.extend(entries),
                    // where the app opens the menu itself, an entry asks it to
                    None => {
                        let ask = MenuEntry::new(shared.ask_command(at), &more).enabled(state.enabled);
                        all.push(if shared.menus_beside { ask.live(Rc::new(|| None)).beside() } else { ask });
                        ours += 1;
                    }
                }
                shared.note_live(&all, ours);
                Some(all)
            }));
        }
        ToolKind::Drop(Opens::Own(own)) | ToolKind::Split(Opens::Own(own)) => {
            let (own, name) = (own.clone(), label);
            e = e.content(move || (Box::new(Frame::new(&name)) as Box<dyn Widget>, alloc::vec![own()]));
        }
        ToolKind::Drop(Opens::List(c)) | ToolKind::Split(Opens::List(c)) | ToolKind::Box(c) | ToolKind::Gallery(c) => {
            let (shared, mut c, first) = (shared.clone(), c.clone(), shared.choose_command(at));
            if matches!(t.kind, ToolKind::Split(_)) {
                c.actions.push(MenuEntry::new(t.command, &label));
            }
            e = e.content(move || (Box::new(shared.list(at, &c).commands(first)) as Box<dyn Widget>, Vec::new()));
        }
        // its room beside the menu, as in the ribbon
        ToolKind::Slot { .. } => {
            let shared = shared.clone();
            e = e.content(move || (Box::new(Panel::of_slot(shared.clone(), at)) as Box<dyn Widget>, Vec::new()));
        }
        ToolKind::Button => {}
    }
    e
}

fn settings(shared: &Shared, env: &Env, g: usize) -> Option<MenuEntry> {
    shared.settings_of(g).map(|c| {
        let e = MenuEntry::new(c, &shared.settings_name(env, g)).enabled(shared.state(c).enabled);
        if let Some(s) = &shared.group(g).settings_text.1 { e.shortcut(s) } else { e }
    })
}

/// The menu of a tab over the toolbars.
pub(crate) fn tab_menu(shared: &Rc<Shared>, env: &Env, tab: usize) -> Vec<MenuEntry> {
    let t = &shared.tabs[tab];
    if !t.menu.is_empty() || !matches!(t.what, Opening::Groups(_)) {
        return shared.checked_entries(&t.menu);
    }
    let mut out = Vec::new();
    let mut before_small = false;
    for (n, g) in shared.groups_seen(tab).into_iter().enumerate() {
        let group = shared.group(g);
        let tools = shared.tools_seen(g, 0..group.tools.len());
        let commands = tools.iter().filter(|i| !group.tools[**i].is_separator()).count();
        // fields one by one would each be a box with nothing around it: the group opens as it is in the ribbon
        let slots = |high: bool| tools.iter().filter(|i| matches!(group.tools[**i].kind, ToolKind::Slot { tall, .. } if tall == high)).count();
        let fields = slots(false) > 1 && 2 * slots(false) >= commands && slots(true) == 0;
        let small = commands <= IN_LINE && !fields;
        if n > 0 && (small || before_small) {
            out.push(MenuEntry::separator());
        }
        before_small = small;
        if fields {
            let (shared, e) = (shared.clone(), MenuEntry::new(0, &group.label));
            out.push(with_icon(e, group.icon).content(move || (Box::new(Panel::of_group(shared.clone(), g)) as Box<dyn Widget>, Vec::new())));
            continue;
        }
        let mut entries: Vec<MenuEntry> = tools.iter().map(|i| entry(shared, (g, *i), &env.words.more)).collect();
        if let Some(s) = settings(shared, env, g) {
            if !small {
                entries.push(MenuEntry::separator());
            }
            entries.push(s);
        }
        if small {
            out.extend(entries);
        } else {
            // one where nothing can be done does not open, as in the ribbon
            out.push(with_icon(MenuEntry::new(0, &group.label).enabled(shared.usable(What::Group(g))).submenu(entries), group.icon));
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
        out.push(MenuEntry::new(Act::Flip(b).command(), if loose { &w.put_back } else { &w.let_loose }).enabled(!locked && (loose || shared.may_be_loose)));
        out.push(MenuEntry::new(Act::HideBar(b).command(), &format!("{} {}", w.hide, shared.bars[b].label)));
        out.extend(shared.bars[b].groups.iter().filter(|g| shared.shows_group(**g)).filter_map(|g| settings(shared, env, *g)));
        out.push(MenuEntry::separator());
    }
    let line = |b: usize| {
        let bar = &shared.bars[b];
        let e = MenuEntry::new(Act::ShowBar(b).command(), &bar.label).checked(a.place(&bar.id).is_some()).stays();
        with_icon(e, shared.group(bar.groups[0]).icon)
    };
    // by tab, when each group is a toolbar
    if shared.bars.iter().all(|b| b.groups.len() == 1) && shared.bars.len() == shared.groups.len() {
        for (t, tab) in shared.tabs.iter().enumerate() {
            let bars: Vec<MenuEntry> = (0..shared.bars.len()).filter(|b| shared.groups[shared.bars[*b].groups[0]].0 == t && shared.shows_bar(*b)).map(line).collect();
            if bars.is_empty() {
                continue;
            }
            out.push(MenuEntry::new(0, &tab.label).submenu(bars));
        }
    } else {
        out.extend((0..shared.bars.len()).filter(|b| shared.shows_bar(*b)).map(line));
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
    shared.tabs_seen().into_iter().filter(|i| !seen.get(*i).copied().unwrap_or(true)).map(|i| MenuEntry::new(Act::Tab(i).command(), &shared.tabs[i].label)).collect()
}
