// SPDX-License-Identifier: MPL-2.0

//! Functions the page calls. Text and pixels go through the module's memory:
//! the page writes in [`uui_input`]; answers are at [`uui_out`], with the
//! length returned by the function that made them.

use std::cell::RefCell;
use std::fmt::Write;

use uui_core::{Button, Checked, Cursor, Key, Mods, Role, Scale, Value};

use crate::{Choice, EXAMPLES, Stage, THEMES, meanings};

#[derive(Default)]
struct Page {
    stages: Vec<Option<Stage>>,
    choice: Choice,
    input: Vec<u8>,
    out: String,
    changed: Vec<[i32; 4]>,
}

thread_local! {
    static PAGE: RefCell<Page> = RefCell::default();
}

fn page<R>(f: impl FnOnce(&mut Page) -> R) -> R {
    PAGE.with_borrow_mut(f)
}

/// Runs `f` on a stage and hands the events it caused to the example.
fn stage<R: Default>(id: usize, f: impl FnOnce(&mut Stage) -> R) -> R {
    page(|p| {
        let Some(Some(s)) = p.stages.get_mut(id) else { return R::default() };
        let r = f(s);
        s.pump();
        r
    })
}

fn quote(out: &mut String, text: &str) {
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

fn mods(bits: u32) -> Mods {
    Mods { shift: bits & 1 != 0, ctrl: bits & 2 != 0, alt: bits & 4 != 0, meta: bits & 8 != 0 }
}

/// Room for `len` bytes of text from the page.
#[unsafe(no_mangle)]
pub extern "C" fn uui_input(len: usize) -> *mut u8 {
    page(|p| {
        p.input.clear();
        p.input.resize(len, 0);
        p.input.as_mut_ptr()
    })
}

/// Where the last text answer is.
#[unsafe(no_mangle)]
pub extern "C" fn uui_out() -> *const u8 {
    page(|p| p.out.as_ptr())
}

/// The examples and the themes, as JSON.
#[unsafe(no_mangle)]
pub extern "C" fn uui_catalogue() -> usize {
    page(|p| {
        let out = &mut p.out;
        out.clear();
        out.push_str("{\"themes\":[");
        for (i, t) in THEMES.iter().enumerate() {
            out.push_str(if i == 0 { "{\"id\":" } else { ",{\"id\":" });
            quote(out, t.id);
            out.push_str(",\"name\":");
            quote(out, t.name);
            _ = write!(out, ",\"dark\":{},\"schemes\":[", t.dark);
            for (j, s) in t.schemes.iter().enumerate() {
                if j > 0 {
                    out.push(',');
                }
                quote(out, s);
            }
            out.push_str("]}");
        }
        out.push_str("],\"examples\":[");
        for (i, e) in EXAMPLES.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            for (key, value) in [("{\"id\":", e.id), (",\"area\":", e.area), (",\"title\":", e.title), (",\"note\":", e.note), (",\"code\":", e.code)] {
                out.push_str(key);
                quote(out, value);
            }
            _ = write!(out, ",\"desktop\":{},\"width\":{},\"height\":{}}}", e.desktop, e.size.0, e.size.1);
        }
        out.push_str("]}");
        out.len()
    })
}

/// Chooses the theme for [`uui_open`] and [`uui_restyle`], and how many pixels
/// of the canvas make a logical one, in 1/65536.
#[unsafe(no_mangle)]
pub extern "C" fn uui_choose(style: usize, frame: usize, dark: bool, scheme: usize, low: bool, scale: u32) {
    page(|p| p.choice = Choice { style, frame, dark, scheme, low, scale: Scale::ratio(scale, 1 << 16) });
}

/// Gives the chosen theme to a stage, which keeps the tokens changed.
#[unsafe(no_mangle)]
pub extern "C" fn uui_restyle(id: usize) {
    page(|p| {
        if let Some(Some(s)) = p.stages.get_mut(id) {
            s.restyle(&p.choice);
        }
    });
}

/// Changes a token of a stage. The input is `name: value`; an empty value gives
/// the theme's back. False when the theme does not have it or the value is not
/// one of its kind.
#[unsafe(no_mangle)]
pub extern "C" fn uui_token(id: usize) -> bool {
    page(|p| {
        let text = String::from_utf8_lossy(&p.input);
        let (Some((name, value)), Some(Some(s))) = (text.split_once(':'), p.stages.get_mut(id)) else { return false };
        let parsed = Value::parse(value);
        (parsed.is_some() || value.trim().is_empty()) && s.set_token(name.trim(), parsed)
    })
}

/// Gives back every token changed in a stage.
#[unsafe(no_mangle)]
pub extern "C" fn uui_tokens_reset(id: usize) {
    stage(id, Stage::reset_tokens);
}

/// The tokens of the theme of a stage, a line `name: value` for each; the
/// length.
#[unsafe(no_mangle)]
pub extern "C" fn uui_tokens(id: usize) -> usize {
    page(|p| {
        p.out.clear();
        if let Some(Some(s)) = p.stages.get(id) {
            s.tokens().iter().for_each(|(name, value)| _ = writeln!(p.out, "{name}: {value}"));
        }
        p.out.len()
    })
}

/// What the tokens are for, a line `name<tab>meaning` for each; the length.
#[unsafe(no_mangle)]
pub extern "C" fn uui_meanings() -> usize {
    page(|p| {
        p.out.clear();
        meanings().iter().for_each(|(name, meaning)| _ = writeln!(p.out, "{name}\t{meaning}"));
        p.out.len()
    })
}

/// Starts an example; answers the number of its stage.
#[unsafe(no_mangle)]
pub extern "C" fn uui_open(example: usize, width: i32, height: i32) -> usize {
    page(|p| {
        let stage = Stage::new(&EXAMPLES[example], &p.choice, width, height);
        let id = p.stages.iter().position(Option::is_none).unwrap_or(p.stages.len());
        if id == p.stages.len() {
            p.stages.push(None);
        }
        p.stages[id] = Some(stage);
        id
    })
}

/// Ends an example.
#[unsafe(no_mangle)]
pub extern "C" fn uui_close(id: usize) {
    page(|p| p.stages[id] = None);
}

/// Height an example takes in a width. Lay it out again after this.
#[unsafe(no_mangle)]
pub extern "C" fn uui_natural(id: usize, width: i32) -> i32 {
    stage(id, |s| s.natural(width))
}

/// Changes the size of a stage.
#[unsafe(no_mangle)]
pub extern "C" fn uui_resize(id: usize, width: i32, height: i32) {
    stage(id, |s| s.resize(width, height));
}

/// Advances the clock; true when the stage has to be painted.
#[unsafe(no_mangle)]
pub extern "C" fn uui_tick(id: usize, milliseconds: u32, motion: bool) -> bool {
    stage(id, |s| {
        s.ui.env.motion = motion;
        s.ui.tick(milliseconds);
    });
    stage(id, |s| s.ui.needs_paint())
}

/// Milliseconds until the next tick that matters, or -1.
#[unsafe(no_mangle)]
pub extern "C" fn uui_wake(id: usize) -> i32 {
    stage(id, |s| Some(s.ui.next_wake().map_or(-1, |t| t.wrapping_sub(s.ui.env.clock).cast_signed().max(0)))).unwrap_or(-1)
}

/// Paints what changed in a stage; answers how many rectangles, which
/// [`uui_changed`] gives as four numbers each.
#[unsafe(no_mangle)]
pub extern "C" fn uui_paint(id: usize) -> usize {
    page(|p| match p.stages.get_mut(id) {
        Some(Some(s)) => {
            p.changed.clear();
            p.changed.extend_from_slice(s.paint());
            p.changed.len()
        }
        _ => 0,
    })
}

/// The rectangles of the last [`uui_paint`].
#[unsafe(no_mangle)]
pub extern "C" fn uui_changed() -> *const [i32; 4] {
    page(|p| p.changed.as_ptr())
}

/// The image of a stage, `width * height * 4` bytes in RGBA.
#[unsafe(no_mangle)]
pub extern "C" fn uui_image(id: usize) -> *const u32 {
    page(|p| match p.stages.get(id) {
        Some(Some(s)) => s.image().as_ptr(),
        _ => core::ptr::null(),
    })
}

/// Pointer input, after a [`uui_tick`] as every input: an animation it starts
/// begins at the clock. 0 move, 1 main button down, 2 up, 3 leave, 4 secondary down.
#[unsafe(no_mangle)]
pub extern "C" fn uui_pointer(id: usize, kind: u32, x: i32, y: i32, count: u8, modifiers: u32) {
    stage(id, |s| match kind {
        0 => s.ui.pointer_move(x, y),
        1 => s.ui.pointer_down(x, y, count, Button::Main, mods(modifiers)),
        2 => s.ui.pointer_up(x, y),
        3 => s.ui.pointer_leave(),
        _ => s.ui.pointer_down(x, y, count, Button::Secondary, mods(modifiers)),
    });
}

/// Wheel, in pixels; true when something used it.
#[unsafe(no_mangle)]
pub extern "C" fn uui_wheel(id: usize, x: i32, y: i32, dy: i32) -> bool {
    stage(id, |s| s.ui.wheel(x, y, dy))
}

/// Key down: the order of the page's table, 100 + n for Fn, or 1000 + a
/// character for a letter. True when the example used it; for Tab, false when
/// the focus goes on to the next element of the page.
///
/// The page keeps the browser from acting on a key that was used, which also
/// stops the character of a space, so it is typed here: only where the key
/// left the focus, since the key may have opened or closed something.
#[unsafe(no_mangle)]
pub extern "C" fn uui_key(id: usize, code: u32, modifiers: u32) -> bool {
    const KEYS: [Key; 14] = [
        Key::Enter, Key::Space, Key::Escape, Key::Tab, Key::Left, Key::Right, Key::Up, Key::Down, Key::Home, Key::End, Key::PageUp,
        Key::PageDown, Key::Backspace, Key::Delete,
    ];
    let key = match code {
        0..=13 => KEYS[code as usize],
        101..=112 => Key::Function((code - 100) as u8),
        1000.. => Key::Letter(char::from_u32(code - 1000).unwrap_or(' ')),
        _ => return false,
    };
    let mods = mods(modifiers);
    stage(id, |s| {
        if key == Key::Tab {
            return s.ui.tab(mods.shift);
        }
        let focus = s.ui.focus();
        let used = s.ui.key(key, mods);
        if used && key == Key::Space && !(mods.ctrl || mods.alt || mods.meta) && s.ui.focus() == focus {
            s.ui.type_char(' ');
        }
        used
    })
}

/// A typed character.
#[unsafe(no_mangle)]
pub extern "C" fn uui_char(id: usize, c: u32) -> bool {
    stage(id, |s| char::from_u32(c).is_some_and(|c| s.ui.type_char(c)))
}

/// The focus went to something else in the page.
#[unsafe(no_mangle)]
pub extern "C" fn uui_blur(id: usize) {
    stage(id, |s| {
        s.ui.dismiss_light();
        s.ui.focus_on(None);
    });
}

/// The browser window became active or inactive while the canvas had the focus.
#[unsafe(no_mangle)]
pub extern "C" fn uui_active(id: usize, on: bool) {
    stage(id, |s| s.ui.activate(on));
}

/// Pastes the text in the input buffer.
#[unsafe(no_mangle)]
pub extern "C" fn uui_paste(id: usize) {
    page(|p| {
        let text = String::from_utf8_lossy(&p.input).into_owned();
        if let Some(Some(s)) = p.stages.get_mut(id) {
            s.ui.paste(&text);
            s.pump();
        }
    });
}

/// True when a component asked for the clipboard.
#[unsafe(no_mangle)]
pub extern "C" fn uui_wants_paste(id: usize) -> bool {
    stage(id, |s| s.ui.wants_paste())
}

/// Text copied since the last call; its length, or -1.
#[unsafe(no_mangle)]
pub extern "C" fn uui_copied(id: usize) -> i32 {
    page(|p| {
        let Some(text) = p.stages.get_mut(id).and_then(|s| s.as_mut()?.ui.take_copied()) else { return -1 };
        p.out = text;
        p.out.len() as i32
    })
}

/// Shape of the pointer, as an index of the page's table.
#[unsafe(no_mangle)]
pub extern "C" fn uui_cursor(id: usize) -> u32 {
    stage(id, |s| match s.ui.cursor() {
        Cursor::Hand => 1,
        Cursor::Text => 2,
        Cursor::SizeHorizontal => 3,
        Cursor::SizeVertical => 4,
        Cursor::SizeDown => 5,
        Cursor::SizeUp => 6,
        _ => 0,
    })
}

/// Last action of the example, as text; its length.
#[unsafe(no_mangle)]
pub extern "C" fn uui_last(id: usize) -> usize {
    page(|p| {
        p.out.clear();
        if let Some(Some(s)) = p.stages.get(id)
            && let Some(action) = s.last
        {
            _ = write!(p.out, "{action:?}");
        }
        p.out.len()
    })
}

/// Assistive technology activated a line of the accessibility tree.
#[unsafe(no_mangle)]
pub extern "C" fn uui_activate(id: usize, line: usize) {
    stage(id, |s| {
        let Some(node) = s.nodes.get(line) else { return };
        match (node.id, node.item) {
            (id, Some(item)) => s.ui.activate_item(id, item),
            (id, None) => s.ui.activate_node(id),
        }
    });
}

/// The accessibility tree as JSON lines; its length.
#[unsafe(no_mangle)]
pub extern "C" fn uui_access(id: usize) -> usize {
    page(|p| {
        let Page { stages, out, .. } = p;
        out.clear();
        out.push('[');
        if let Some(Some(s)) = stages.get_mut(id) {
            for (i, n) in s.describe().iter().enumerate() {
                let (a, r) = (&n.access, n.rect);
                _ = write!(out, "{}{{\"depth\":{},\"rect\":[{},{},{},{}],\"focused\":{}", if i > 0 { "," } else { "" }, n.depth, r[0], r[1], r[2], r[3], n.focused);
                out.push_str(",\"role\":");
                quote(out, role(a.role));
                out.push_str(",\"name\":");
                quote(out, &a.name);
                if let Some(value) = &a.value {
                    out.push_str(",\"value\":");
                    quote(out, value);
                }
                if let Some((now, min, max)) = a.range {
                    _ = write!(out, ",\"range\":[{now},{min},{max}]");
                }
                if let Some(c) = a.checked {
                    out.push_str(match c {
                        Checked::Off => ",\"checked\":\"false\"",
                        Checked::On => ",\"checked\":\"true\"",
                        Checked::Mixed => ",\"checked\":\"mixed\"",
                    });
                }
                for (key, value) in [("selected", a.selected), ("expanded", a.expanded), ("disabled", a.disabled.then_some(true))] {
                    if let Some(on) = value {
                        _ = write!(out, ",\"{key}\":{on}");
                    }
                }
                if let Some(item) = a.active_item {
                    _ = write!(out, ",\"active\":{item}");
                }
                if let Some(item) = n.item {
                    _ = write!(out, ",\"item\":{item}");
                }
                if let Some((at, of)) = a.position {
                    _ = write!(out, ",\"position\":[{at},{of}]");
                }
                out.push('}');
            }
        }
        out.push(']');
        out.len()
    })
}

/// The ARIA role.
fn role(role: Role) -> &'static str {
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
        Role::Separator => "separator",
        Role::Image => "img",
        _ => "group",
    }
}
