// SPDX-License-Identifier: MPL-2.0

//! Functions the page calls. Text and pixels go through the module's memory:
//! the page writes in [`uui_input`]; answers are at [`uui_out`], with the
//! length returned by the function that made them.

use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt::Write;

use uui_core::{Access, AccessAction, AccessLine, AccessNode, Button, Checked, Cursor, Key, Live, Micros, Mods, NodeId, Pacer, Popup, Rect, Role, Scale, Slide, TextRole, Value};

use uui_render_soft::{Bands, Rgba};

use crate::{Choice, EXAMPLES, Screen, Stage, THEMES, meanings};

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "page")]
unsafe extern "C" {
    /// Puts a strip of pixels, in the order of a canvas, on the canvas of the
    /// stage that is painting.
    fn put(pixels: *const Rgba, x: i32, y: i32, width: i32, height: i32);

    /// Moves a rectangle of the same canvas; false when the page would rather
    /// have it painted.
    fn slide(x: i32, y: i32, width: i32, height: i32, dx: i32, dy: i32) -> bool;
}

/// Outside the web nothing is shown.
#[cfg(not(target_arch = "wasm32"))]
unsafe fn put(_: *const Rgba, _: i32, _: i32, _: i32, _: i32) {}

#[cfg(not(target_arch = "wasm32"))]
unsafe fn slide(_: i32, _: i32, _: i32, _: i32, _: i32, _: i32) -> bool {
    false
}

/// The canvas of the stage that is painting: the only one that keeps the image.
struct Canvas;

impl Screen<Rgba> for Canvas {
    fn slide(&mut self, s: &Slide) -> bool {
        let r = s.from();
        // SAFETY: only numbers go to the page.
        unsafe { slide(r[0], r[1], r[2] - r[0], r[3] - r[1], s.dx, s.dy) }
    }

    fn put(&mut self, r: Rect, pixels: &[Rgba], _: usize) {
        // SAFETY: the page only reads the pixels of the strip, before it returns.
        unsafe { put(pixels.as_ptr(), r[0], r[1], r[2] - r[0], r[3] - r[1]) }
    }
}

#[derive(Default)]
struct Page {
    stages: Vec<Option<Stage>>,
    choice: Choice,
    input: Vec<u8>,
    out: String,
    /// The buffer every stage paints in.
    bands: Bands<Rgba>,
    /// A number for each component told to the page, by stage, and the last one
    /// given. The page keeps the element of a component while it lives.
    numbers: HashMap<(usize, NodeId), u32>,
    number: u32,
    caret: [i32; 2],
    /// When what moves is painted: all the examples of the page share the time
    /// there is.
    pacer: Pacer<usize>,
}

/// The clock of the page, `performance.now()`, as the engine has it.
fn micros(milliseconds: f64) -> Micros {
    (milliseconds * 1000.0) as Micros
}

thread_local! {
    // strips four times the usual: each one costs a call to the browser
    static PAGE: RefCell<Page> = RefCell::new(Page { bands: Bands::with(512, 256 * 1024), ..Page::default() });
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
/// of the canvas make a logical one, in 1/65536. `rtl` is what the page says of its direction.
#[unsafe(no_mangle)]
pub extern "C" fn uui_choose(style: usize, frame: usize, dark: bool, scheme: usize, low: bool, scale: u32, rtl: bool) {
    page(|p| p.choice = Choice { style, frame, dark, scheme, low, rtl, scale: Scale::ratio(scale, 1 << 16) });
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
    page(|p| {
        p.stages[id] = None;
        p.pacer.gone(id);
        p.numbers.retain(|(stage, _), _| *stage != id);
    });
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
    let slow = page(|p| p.pacer.is_slow(micros(milliseconds.into())));
    stage(id, |s| {
        s.ui.set_system_motion(motion);
        s.ui.hurry(slow);
        s.ui.tick(milliseconds);
    });
    stage(id, |s| s.ui.needs_paint())
}

/// Tells that a stage has something to paint or not, and whether anybody sees it.
#[unsafe(no_mangle)]
pub extern "C" fn uui_moves(id: usize, on: bool, seen: bool) {
    page(|p| {
        p.pacer.moves(id, on);
        p.pacer.hidden(id, !seen);
    });
}

/// Whether the page has to ask the browser for its next picture
/// (`requestAnimationFrame`), and then call [`uui_picture`]. True once for each.
#[unsafe(no_mangle)]
pub extern "C" fn uui_request(now: f64) -> bool {
    page(|p| p.pacer.request(micros(now))).is_some()
}

/// The browser goes to its next picture. When it is true, the page paints each
/// stage of [`uui_next`] and then calls [`uui_end`].
#[unsafe(no_mangle)]
pub extern "C" fn uui_picture(now: f64) -> bool {
    page(|p| p.pacer.picture(micros(now)))
}

/// The next stage to paint, or -1.
#[unsafe(no_mangle)]
pub extern "C" fn uui_next() -> i32 {
    page(|p| p.pacer.next_window()).map_or(-1, |id| id as i32)
}

/// All of the picture is painted.
#[unsafe(no_mangle)]
pub extern "C" fn uui_end(now: f64) {
    page(|p| p.pacer.end(micros(now)));
}

/// Milliseconds until the next tick that matters, or -1.
#[unsafe(no_mangle)]
pub extern "C" fn uui_wake(id: usize) -> i32 {
    stage(id, |s| Some(s.ui.next_wake().map_or(-1, |t| t.wrapping_sub(s.ui.env.clock).cast_signed().max(0)))).unwrap_or(-1)
}

/// The canvas of a stage lost its image: all of it is painted again.
#[unsafe(no_mangle)]
pub extern "C" fn uui_repaint(id: usize) {
    stage(id, |s| s.ui.relayout());
}

/// Paints what changed in a stage: `slide` of the page moves what scrolled, and then
/// `put` gets each strip.
#[unsafe(no_mangle)]
pub extern "C" fn uui_paint(id: usize) {
    page(|p| {
        if let Some(Some(s)) = p.stages.get_mut(id) {
            s.paint(&mut p.bands, &mut Canvas);
        }
    });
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
/// character for a letter. 0 when the example did not use it; for Tab, when the
/// focus goes on to the next element of the page. 1 when it did.
///
/// 2 is a space that was used and is still to be typed, because the focus stayed
/// where it was: a real field types it by itself, and for the rest it goes to
/// [`uui_char`].
#[unsafe(no_mangle)]
pub extern "C" fn uui_key(id: usize, code: u32, modifiers: u32) -> u32 {
    const KEYS: [Key; 14] = [
        Key::Enter, Key::Space, Key::Escape, Key::Tab, Key::Left, Key::Right, Key::Up, Key::Down, Key::Home, Key::End, Key::PageUp,
        Key::PageDown, Key::Backspace, Key::Delete,
    ];
    let key = match code {
        0..=13 => KEYS[code as usize],
        101..=112 => Key::Function((code - 100) as u8),
        1000.. => Key::Letter(char::from_u32(code - 1000).unwrap_or(' ')),
        _ => return 0,
    };
    let mods = mods(modifiers);
    stage(id, |s| {
        if key == Key::Tab {
            return s.ui.tab(mods.shift).into();
        }
        let focus = s.ui.focus();
        let used = s.ui.key(key, mods);
        let types = key == Key::Space && !(mods.ctrl || mods.alt || mods.meta) && s.ui.focus() == focus;
        u32::from(used) + u32::from(used && types)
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
        Cursor::Move => 7,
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

/// Does what assistive technology asks of a line of the accessibility tree: 0
/// focus, 1 activate, 2 increase, 3 decrease, 4 the number `value`, 5 expand, 6
/// collapse, 7 reveal. True when it was done.
#[unsafe(no_mangle)]
pub extern "C" fn uui_do(id: usize, line: usize, action: u32, value: i32) -> bool {
    let action = match action {
        0 => AccessAction::Focus,
        1 => AccessAction::Activate,
        2 => AccessAction::Increase,
        3 => AccessAction::Decrease,
        4 => AccessAction::SetValue(value),
        5 => AccessAction::Expand,
        6 => AccessAction::Collapse,
        _ => AccessAction::Reveal,
    };
    stage(id, |s| s.nodes.get(line).map(|n| (n.id, n.item)).is_some_and(|(node, item)| s.ui.access_do(node, item, action)))
}

/// Selects in a field, from the anchor to the caret, in UTF-16 units.
#[unsafe(no_mangle)]
pub extern "C" fn uui_select(id: usize, line: usize, anchor: usize, caret: usize) -> bool {
    stage(id, |s| s.nodes.get(line).map(|n| n.id).is_some_and(|node| select(s, node, anchor, caret)))
}

/// Puts the text in the input buffer in place of what is between two positions
/// of a field, in UTF-16 units: what the browser did in its own element.
#[unsafe(no_mangle)]
pub extern "C" fn uui_edit(id: usize, line: usize, from: usize, to: usize) {
    let text = page(|p| String::from_utf8_lossy(&p.input).into_owned());
    stage(id, |s| {
        let Some(node) = s.nodes.get(line).map(|n| n.id) else { return };
        // a character at the caret is typing: selecting first would close the list
        // of a combo box, as a click in the field does
        let (value, at) = field(s, node);
        let here = s.ui.focus() == Some(node) && at.is_some_and(|(a, c)| (a.min(c), a.max(c)) == (byte(&value, from), byte(&value, to)));
        let mut chars = text.chars();
        match (chars.next(), chars.next()) {
            (Some(c), None) if here && !s.ui.wants_paste() => _ = s.ui.type_char(c),
            _ if here || select(s, node, from, to) => s.ui.paste(&text),
            _ => {}
        }
    });
}

/// Anchor and caret of a field in UTF-16 units, or -1 in what is not one.
#[unsafe(no_mangle)]
pub extern "C" fn uui_caret(id: usize, line: usize) -> *const [i32; 2] {
    let at = stage(id, |s| {
        let node = s.nodes.get(line)?.id;
        let (value, at) = field(s, node);
        at.map(|(a, c)| [units(&value, a), units(&value, c)])
    });
    page(|p| {
        p.caret = at.unwrap_or([-1; 2]);
        &raw const p.caret
    })
}

/// The font of the text of a field: size in 1/64 of a pixel, weight and faces,
/// with a tab between them; the length.
#[unsafe(no_mangle)]
pub extern "C" fn uui_font(id: usize) -> usize {
    page(|p| {
        p.out.clear();
        if let Some(Some(s)) = p.stages.get(id) {
            let look = s.ui.env.style.text(TextRole::Body);
            _ = write!(p.out, "{}\t{}\t{}", s.ui.env.scale().px64(look.size), look.weight, look.faces.join(","));
        }
        p.out.len()
    })
}

/// The text of a field, and its anchor and caret in bytes.
fn field(s: &mut Stage, node: NodeId) -> (String, Option<(usize, usize)>) {
    let value = s.ui.access().into_iter().find(|n| n.id == node && n.item.is_none()).and_then(|n| n.access.value).unwrap_or_default();
    let at = s.ui.access_text(node).map(|t| (t.anchor.min(value.len()), t.caret.min(value.len())));
    (value, at)
}

fn select(s: &mut Stage, node: NodeId, anchor: usize, caret: usize) -> bool {
    let value = field(s, node).0;
    s.ui.access_do(node, None, AccessAction::Select(byte(&value, anchor), byte(&value, caret)))
}

/// The byte at a position in UTF-16 units; inside a pair, the start of it.
fn byte(text: &str, unit: usize) -> usize {
    let mut n = 0;
    for (at, c) in text.char_indices() {
        n += c.len_utf16();
        if n > unit {
            return at;
        }
    }
    text.len()
}

fn units(text: &str, byte: usize) -> i32 {
    text.char_indices().take_while(|(at, _)| *at < byte).map(|(_, c)| c.len_utf16() as i32).sum()
}

/// The accessibility tree as JSON, a line for each node; its length. What is not
/// told is what [`Access::default`] has.
///
/// `node` and `item` name a line while it exists. A component that Tab stops at
/// has `stop`; one that opened something has in `opens` the node of it. A field
/// has `text`: left (right, from right to left), top and height of its first line, and then where each of
/// the others begins, in UTF-16 units. One whose text goes against the window has `dir` too, "auto" when its lines
/// are of both kinds, and `far`, the other end of the first line.
#[unsafe(no_mangle)]
pub extern "C" fn uui_access(id: usize) -> usize {
    page(|p| {
        let Page { stages, out, numbers, number, .. } = p;
        out.clear();
        out.push('[');
        if let Some(Some(s)) = stages.get_mut(id) {
            s.describe();
            let stops = s.ui.tab_order();
            let mut number = |node| {
                *numbers.entry((id, node)).or_insert_with(|| {
                    *number += 1;
                    *number
                })
            };
            for (i, n) in s.nodes.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                _ = write!(out, "{{\"node\":{},\"depth\":{},\"rect\":", number(n.id), n.depth);
                rect(out, n.rect);
                told(out, n);
                if n.item.is_none() {
                    if stops.contains(&n.id) {
                        out.push_str(",\"stop\":true");
                    }
                    if let Some(layer) = s.ui.owned_layer(n.id) {
                        _ = write!(out, ",\"opens\":{}", number(layer));
                    }
                    if let Some(t) = s.ui.access_text(n.id)
                        && let Some(l) = t.lines.first()
                    {
                        let value = n.access.value.as_deref().unwrap_or_default();
                        let rtl = s.ui.is_rtl();
                        let (start, far) = if rtl { (2, 0) } else { (0, 2) };
                        // an empty line has no direction
                        let written = |l: &&AccessLine| !value.get(l.start..l.end).unwrap_or_default().trim_end_matches('\n').is_empty();
                        if t.lines.iter().filter(written).any(|l| l.rtl != rtl) {
                            let both = t.lines.iter().filter(written).any(|l| l.rtl == rtl);
                            _ = write!(out, ",\"dir\":\"{}\",\"far\":{}", if both { "auto" } else if rtl { "ltr" } else { "rtl" }, l.rect[far]);
                        }
                        _ = write!(out, ",\"text\":[{},{},{}", l.rect[start], l.rect[1], l.rect[3] - l.rect[1]);
                        t.lines[1..].iter().for_each(|l| _ = write!(out, ",{}", units(value, l.start)));
                        out.push(']');
                    }
                }
                out.push('}');
            }
        }
        out.push(']');
        out.len()
    })
}

fn rect(out: &mut String, r: Rect) {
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

/// The ARIA role, before what the page makes of it by what is around it.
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positions_go_between_bytes_and_units() {
        let text = "aé😀b";
        assert_eq!([0, 1, 2, 3, 4, 5, 9].map(|u| byte(text, u)), [0, 1, 3, 3, 7, 8, 8]);
        assert_eq!([0, 1, 3, 7, 8].map(|b| units(text, b)), [0, 1, 2, 4, 5]);
    }
}
