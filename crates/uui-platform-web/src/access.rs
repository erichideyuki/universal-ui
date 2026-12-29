// SPDX-License-Identifier: MPL-2.0

//! The accessibility tree as JSON. The page makes an element over the canvas of
//! each line.

use std::fmt::Write;
use std::hash::Hash;

use uui_core::{Access, AccessNode, Checked, Live, Popup, Rect, Role, Ui};

use crate::Numbers;

/// Writes the lines of [`Ui::access`] as an array, an object for each. What is not
/// told is what [`Access::default`] has.
///
/// `node` and `item` name a line while it exists. A component that Tab stops at
/// has `stop`; one that opened something has in `opens` the node of it. `tree` is whose numbers they are.
///
/// `more` writes the members only this host has, each as `,"name":value`; it is called for every line, items too.
pub fn lines<K: Copy + Eq + Hash>(
    out: &mut String, ui: &mut Ui, nodes: &[AccessNode], numbers: &mut Numbers<K>, tree: K, mut more: impl FnMut(&mut String, &mut Ui, &AccessNode),
) {
    let stops = ui.tab_order();
    out.push('[');
    for (i, n) in nodes.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        _ = write!(out, "{{\"node\":{},\"depth\":{},\"rect\":", numbers.of(tree, n.id), n.depth);
        rect(out, n.rect);
        told(out, n);
        if n.item.is_none() {
            if stops.contains(&n.id) {
                out.push_str(",\"stop\":true");
            }
            if let Some(layer) = ui.owned_layer(n.id) {
                _ = write!(out, ",\"opens\":{}", numbers.of(tree, layer));
            }
        }
        more(out, ui, n);
        out.push('}');
    }
    out.push(']');
    numbers.tidy(tree, nodes);
}

/// Writes a text as a string of JSON.
pub fn quote(out: &mut String, text: &str) {
    out.push('"');
    for c in text.chars() {
        match c {
            '"' | '\\' => out.extend(['\\', c]),
            '\n' => out.push_str("\\n"),
            c if c < ' ' => _ = write!(out, "\\u{:04x}", c as u32),
            c => out.push(c),
        }
    }
    out.push('"');
}

/// Writes a rectangle: left, top, right and bottom.
pub fn rect(out: &mut String, r: Rect) {
    _ = write!(out, "[{},{},{},{}]", r[0], r[1], r[2], r[3]);
}

/// The data of a node, as members of a JSON object.
fn told(out: &mut String, n: &AccessNode) {
    // without `..`, so that a new member of the contract is not forgotten here
    let Access {
        role: r, name, value, range, checked, selected, disabled, active_item, position, expanded, description, invalid, required, read_only, multiline,
        password, placeholder, level, popup, shortcut, multiselect, vertical, sorted, cell, live, current, modal,
    } = &n.access;
    let live = live.map(|l| match l {
        Live::Polite => "polite",
        Live::Assertive => "assertive",
    });
    let popup = popup.map(|p| match p {
        Popup::Menu => "menu",
        Popup::List => "listbox",
        Popup::Dialog => "dialog",
    });
    let checked = checked.map(|c| match c {
        Checked::Off => "false",
        Checked::On => "true",
        Checked::Mixed => "mixed",
    });
    let some = |text: &'_ String| (!text.is_empty()).then(|| text.clone());
    let texts = [
        ("role", some(&role(*r).into())), ("name", some(name)), ("value", value.clone()), ("description", some(description)), ("placeholder", some(placeholder)),
        ("shortcut", some(shortcut)), ("checked", checked.map(String::from)), ("popup", popup.map(String::from)), ("live", live.map(String::from)),
    ];
    for (key, value) in texts {
        if let Some(value) = value {
            _ = write!(out, ",\"{key}\":");
            quote(out, &value);
        }
    }
    let flag = |on: &bool| on.then_some(true);
    let flags = [
        ("selected", *selected), ("expanded", *expanded), ("vertical", *vertical), ("sorted", *sorted), ("focused", flag(&n.focused)), ("disabled", flag(disabled)),
        ("invalid", flag(invalid)), ("required", flag(required)), ("readonly", flag(read_only)), ("multiline", flag(multiline)), ("password", flag(password)),
        ("multiselect", flag(multiselect)), ("current", flag(current)), ("modal", flag(modal)),
    ];
    for (key, value) in flags {
        if let Some(on) = value {
            _ = write!(out, ",\"{key}\":{on}");
        }
    }
    for (key, value) in [("active", *active_item), ("item", n.item), ("level", level.map(|l| l as usize))] {
        if let Some(value) = value {
            _ = write!(out, ",\"{key}\":{value}");
        }
    }
    for (key, pair) in [("position", position), ("cell", cell)] {
        if let Some((a, b)) = pair {
            _ = write!(out, ",\"{key}\":[{a},{b}]");
        }
    }
    if let Some((now, min, max)) = range {
        _ = write!(out, ",\"range\":[{now},{min},{max}]");
    }
}

/// The ARIA role, before what the page makes of it by what is around it; empty for a
/// text.
pub fn role(role: Role) -> &'static str {
    match role {
        Role::None | Role::Text => "",
        Role::Heading => "heading",
        Role::Button => "button",
        Role::CheckBox => "checkbox",
        Role::Radio => "radio",
        Role::Switch => "switch",
        Role::Slider => "slider",
        Role::Progress => "progressbar",
        Role::TextField => "textbox",
        Role::SearchField => "searchbox",
        Role::ComboBox => "combobox",
        Role::SpinButton => "spinbutton",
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
        Role::Alert => "alert",
        Role::Navigation => "navigation",
        Role::ToolBar => "toolbar",
        Role::Table => "table",
        Role::Grid => "grid",
        Role::Row => "row",
        Role::Cell => "cell",
        Role::ColumnHeader => "columnheader",
        Role::Link => "link",
        Role::Separator => "separator",
        Role::Image => "img",
        // ARIA has no window: its `window` role is abstract
        Role::Group | Role::Window => "group",
    }
}
