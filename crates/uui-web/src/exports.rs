// SPDX-License-Identifier: MPL-2.0

//! The functions the page calls. None may be called while another runs, so not from inside one of [`crate::page`].
//!
//! A text or a tape for the module goes to the room that [`uui_input`] gives, and then the page calls the function that reads it. A
//! text of the module is as long as the function answers, and is at [`uui_out`].
//!
//! Coordinates are in pixels of the display, from the corner of the strip. `id` is what [`uui_new`] answered; with a number that is no
//! ribbon nothing happens.

use std::cell::RefCell;
use std::fmt::Write;

use uui_core::{Micros, Pacer, Rgb, Scale, Value};
use uui_platform_web::Numbers;
use uui_platform_web::access::quote;
use uui_platform_web::themes::THEMES;

use crate::page;
use crate::stage::{Look, Painter, Stage};
use crate::tape::VERSION;

#[derive(Default)]
struct Page {
    stages: Vec<Option<Stage>>,
    input: Vec<u8>,
    out: String,
    /// Why the last tape was refused.
    error: String,
    painter: Painter,
    /// A number for each component told to the page, by ribbon.
    numbers: Numbers<usize>,
    /// When what moves is painted: the ribbons of the page share the time there is.
    pacer: Pacer<usize>,
}

thread_local! {
    static PAGE: RefCell<Page> = RefCell::default();
}

fn page<R>(f: impl FnOnce(&mut Page) -> R) -> R {
    PAGE.with_borrow_mut(f)
}

/// Runs `f` on a ribbon, and takes what came of it.
fn stage<R: Default>(id: usize, f: impl FnOnce(&mut Stage) -> R) -> R {
    page(|p| {
        let Some(Some(s)) = p.stages.get_mut(id) else { return R::default() };
        let r = f(s);
        s.pump();
        r
    })
}

/// Writes a text for the page; its length.
fn say(f: impl FnOnce(&mut Page, &mut String)) -> usize {
    page(|p| {
        let mut out = std::mem::take(&mut p.out);
        out.clear();
        f(p, &mut out);
        p.out = out;
        p.out.len()
    })
}

/// The clock of the page, `performance.now()`, as the engine has it.
fn micros(milliseconds: f64) -> Micros {
    (milliseconds * 1000.0) as Micros
}

/// `how` is 1 for the dark form of the theme, 2 for from right to left, and 3 for both.
fn look(scale: u32, theme: usize, how: u32, accent: i32) -> Look {
    let accent = (accent >= 0).then_some(accent as Rgb & 0x00FF_FFFF);
    Look { theme, dark: how & 1 != 0, rtl: how & 2 != 0, accent, scale: Scale::ratio(scale.max(1), 1 << 16) }
}

/// The version of the contract with the page.
#[unsafe(no_mangle)]
pub extern "C" fn uui_abi() -> u32 {
    VERSION.into()
}

/// Room for `len` bytes from the page.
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

/// Why the last tape was refused; its length.
#[unsafe(no_mangle)]
pub extern "C" fn uui_error() -> usize {
    say(|p, out| out.push_str(&p.error))
}

/// The themes as JSON, in the order of their numbers; its length.
#[unsafe(no_mangle)]
pub extern "C" fn uui_themes() -> usize {
    say(|_, out| {
        for (i, t) in THEMES.iter().enumerate() {
            out.push_str(if i == 0 { "[{\"id\":" } else { ",{\"id\":" });
            quote(out, t.id);
            out.push_str(",\"name\":");
            quote(out, t.name);
            _ = write!(out, ",\"dark\":{}}}", t.dark);
        }
        out.push(']');
    })
}

/// Makes the ribbon of the description in the input; its number, or -1 when the description is refused ([`uui_error`]). `scale` is
/// how many pixels of the display make a logical one, in 1/65536; `how` is 1 for the dark form of the theme, plus 2 for from right to left; `accent` is `0xRRGGBB`, or -1 for that of the theme.
#[unsafe(no_mangle)]
pub extern "C" fn uui_new(width: i32, height: i32, scale: u32, theme: usize, how: u32, accent: i32) -> i32 {
    page(|p| {
        let id = p.stages.iter().position(Option::is_none).unwrap_or(p.stages.len());
        match Stage::new(id as u32, &p.input, look(scale, theme, how, accent), (width.max(1), height.max(1))) {
            Ok(stage) => {
                if id == p.stages.len() {
                    p.stages.push(None);
                }
                p.stages[id] = Some(stage);
                id as i32
            }
            Err(why) => {
                p.error = why;
                -1
            }
        }
    })
}

/// Ends a ribbon. Its number may be given to another.
#[unsafe(no_mangle)]
pub extern "C" fn uui_free(id: usize) {
    page(|p| {
        if let Some(s) = p.stages.get_mut(id) {
            *s = None;
            p.pacer.gone(id);
            p.numbers.gone(id);
        }
    });
}

/// Does the changes of the state tape in the input: 0, or -1 when it is refused ([`uui_error`]) and nothing changed.
#[unsafe(no_mangle)]
pub extern "C" fn uui_state(id: usize) -> i32 {
    page(|p| {
        let Some(Some(s)) = p.stages.get_mut(id) else { return 0 };
        let done = s.change(&p.input);
        s.pump();
        match done {
            Ok(()) => 0,
            Err(why) => {
                p.error = why;
                -1
            }
        }
    })
}

/// Gives a ribbon another look; the tokens changed stay.
#[unsafe(no_mangle)]
pub extern "C" fn uui_look(id: usize, scale: u32, theme: usize, how: u32, accent: i32) {
    stage(id, |s| s.restyle(look(scale, theme, how, accent)));
}

/// Changes a token. The input is `name: value`; an empty value gives the theme's back. 0 when the theme does not have it, or the
/// value is not one of its kind.
#[unsafe(no_mangle)]
pub extern "C" fn uui_token(id: usize) -> u32 {
    page(|p| {
        let text = String::from_utf8_lossy(&p.input);
        let (Some((name, value)), Some(Some(s))) = (text.split_once(':'), p.stages.get_mut(id)) else { return false };
        let parsed = Value::parse(value);
        let known = (parsed.is_some() || value.trim().is_empty()) && s.set_token(name.trim(), parsed);
        s.pump();
        known
    })
    .into()
}

/// The tokens of the theme of a ribbon, a line `name: value` for each; the length.
#[unsafe(no_mangle)]
pub extern "C" fn uui_tokens(id: usize) -> usize {
    say(|p, out| {
        if let Some(Some(s)) = p.stages.get(id) {
            s.tokens().iter().for_each(|(name, value)| _ = writeln!(out, "{name}: {value}"));
        }
    })
}

/// The families of the interface of the app, in the input as CSS has them, for the themes with no font of their own; empty for none.
#[unsafe(no_mangle)]
pub extern "C" fn uui_family(id: usize) {
    page(|p| {
        let family = String::from_utf8_lossy(&p.input);
        if let Some(Some(s)) = p.stages.get_mut(id) {
            s.set_family(&family);
            s.pump();
        }
    });
}

/// The font of the labels of a ribbon as JSON, `{"faces":[..],"size":n,"line":n,"weight":n}` in logical pixels; its length, 0 without one.
#[unsafe(no_mangle)]
pub extern "C" fn uui_font(id: usize) -> usize {
    say(|p, out| {
        if let Some(Some(s)) = p.stages.get(id) {
            s.write_font(out);
        }
    })
}

/// The editor has another size.
#[unsafe(no_mangle)]
pub extern "C" fn uui_size(id: usize, width: i32, height: i32) {
    stage(id, |s| s.resize(width.max(1), height.max(1)));
}

/// Where what opens may go: what is seen of the page. The page tells it before each input.
#[unsafe(no_mangle)]
pub extern "C" fn uui_room(id: usize, left: i32, top: i32, right: i32, bottom: i32) {
    stage(id, |s| s.set_room([left, top, right.max(left), bottom.max(top)]));
}

/// Opens every font again: one that the page did not have arrived.
#[unsafe(no_mangle)]
pub extern "C" fn uui_fonts(id: usize) {
    stage(id, Stage::fonts_changed);
}

/// Advances the clock, before each input and each frame; 1 when there is something to paint.
#[unsafe(no_mangle)]
pub extern "C" fn uui_tick(id: usize, milliseconds: u32, motion: u32) -> u32 {
    let slow = page(|p| p.pacer.is_slow(micros(milliseconds.into())));
    stage(id, |s| s.tick(milliseconds, motion != 0, slow));
    stage(id, |s| s.needs_paint()).into()
}

/// Milliseconds until the next tick that matters, or -1.
#[unsafe(no_mangle)]
pub extern "C" fn uui_wake(id: usize) -> i32 {
    stage(id, |s| Some(s.wake())).unwrap_or(-1)
}

/// Tells that a ribbon has something to paint or not, and whether anybody sees it.
#[unsafe(no_mangle)]
pub extern "C" fn uui_moves(id: usize, on: u32, seen: u32) {
    page(|p| {
        if matches!(p.stages.get(id), Some(Some(_))) {
            p.pacer.moves(id, on != 0);
            p.pacer.hidden(id, seen == 0);
        }
    });
}

/// 1 when the page has to ask the browser for its next picture (`requestAnimationFrame`), and then call [`uui_picture`]. Once for
/// each.
#[unsafe(no_mangle)]
pub extern "C" fn uui_request(now: f64) -> u32 {
    page(|p| p.pacer.request(micros(now))).is_some().into()
}

/// The browser goes to its next picture. When it is 1, the page shows each ribbon of [`uui_next`] and then calls [`uui_end`].
#[unsafe(no_mangle)]
pub extern "C" fn uui_picture(now: f64) -> u32 {
    page(|p| p.pacer.picture(micros(now))).into()
}

/// The next ribbon to show, or -1.
#[unsafe(no_mangle)]
pub extern "C" fn uui_next() -> i32 {
    page(|p| p.pacer.next_window()).map_or(-1, |id| id as i32)
}

/// All of the picture was shown.
#[unsafe(no_mangle)]
pub extern "C" fn uui_end(now: f64) {
    page(|p| p.pacer.end(micros(now)));
}

/// Takes what changed, and says where each surface and each slot is, as JSON; its length, 0 without a ribbon.
#[unsafe(no_mangle)]
pub extern "C" fn uui_frame(id: usize) -> usize {
    say(|p, out| {
        if let Some(Some(s)) = p.stages.get_mut(id) {
            s.frame(out);
            s.pump();
        }
    })
}

/// Paints a surface, by its place in the last frame: what changed of it, or all of it when `whole` is not 0. The page gets the pixels
/// a strip at a time.
#[unsafe(no_mangle)]
pub extern "C" fn uui_paint(id: usize, surface: usize, whole: u32) {
    page(|p| {
        if let Some(Some(s)) = p.stages.get_mut(id) {
            s.paint(&mut p.painter, surface, whole != 0, &mut page::put);
        }
    });
}

/// A canvas lost its image: every surface is dirty in the next frame.
#[unsafe(no_mangle)]
pub extern "C" fn uui_repaint(id: usize) {
    stage(id, Stage::repaint);
}

/// The pointer: 0 it moved, 1 its main button went down and 2 up, 3 it left, 4 the secondary button went down. `count` is that of the
/// clicks one after the other, and `mods` 1 Shift, 2 Ctrl, 4 Alt and 8 Meta.
#[unsafe(no_mangle)]
pub extern "C" fn uui_pointer(id: usize, kind: u32, x: i32, y: i32, count: u32, mods: u32) {
    stage(id, |s| s.pointer(kind, x, y, count.min(255) as u8, mods));
}

/// The wheel, in pixels; 1 when something used it.
#[unsafe(no_mangle)]
pub extern "C" fn uui_wheel(id: usize, x: i32, y: i32, dy: i32) -> u32 {
    stage(id, |s| s.wheel(x, y, dy)).into()
}

/// A key goes down: the codes and the answers are those of [`uui_platform_web::input::press`].
#[unsafe(no_mangle)]
pub extern "C" fn uui_key(id: usize, code: u32, mods: u32) -> u32 {
    stage(id, |s| s.key(code, mods))
}

/// A character that was typed; 1 when something used it.
#[unsafe(no_mangle)]
pub extern "C" fn uui_char(id: usize, c: u32) -> u32 {
    stage(id, |s| char::from_u32(c).is_some_and(|c| s.typed(c))).into()
}

/// The focus went to something else in the page: what is open closes.
#[unsafe(no_mangle)]
pub extern "C" fn uui_blur(id: usize) {
    stage(id, Stage::blur);
}

/// The browser window became active or inactive while the ribbon had the focus.
#[unsafe(no_mangle)]
pub extern "C" fn uui_active(id: usize, on: u32) {
    stage(id, |s| s.activate(on != 0));
}

/// The shape of the pointer, as an index of the table of the page.
#[unsafe(no_mangle)]
pub extern "C" fn uui_cursor(id: usize) -> u32 {
    stage(id, |s| s.cursor())
}

/// Does what assistive technology asks of a line of the last [`uui_access`]: 0 focus, 1 activate, 2 increase, 3 decrease, 4 the number
/// `value`, 5 expand, 6 collapse, 7 reveal. 1 when it was done.
#[unsafe(no_mangle)]
pub extern "C" fn uui_do(id: usize, line: usize, action: u32, value: i32) -> u32 {
    stage(id, |s| s.ask(line, action, value)).into()
}

/// What is open: 1 a menu, 2 a panel (a group that became a button, what is behind a », the ribbon over the document), 3 both.
#[unsafe(no_mangle)]
pub extern "C" fn uui_layers(id: usize) -> u32 {
    stage(id, Stage::open)
}

/// Closes what [`uui_layers`] calls by these numbers, with what was opened from it: what is above a surface of the last frame, which for
/// the strip (0) and the toolbars is all of it.
#[unsafe(no_mangle)]
pub extern "C" fn uui_dismiss(id: usize, bits: u32, above: usize) {
    stage(id, |s| s.dismiss(bits, above));
}

/// The menu that the app opened itself closed.
#[unsafe(no_mangle)]
pub extern "C" fn uui_host_closed(id: usize) {
    stage(id, Stage::host_closed);
}

/// What happened since the last time, in order, as a JSON array; its length, 0 without a ribbon.
#[unsafe(no_mangle)]
pub extern "C" fn uui_events(id: usize) -> usize {
    say(|p, out| {
        if let Some(Some(s)) = p.stages.get_mut(id) {
            s.write_news(out);
        }
    })
}

/// The lines of the accessibility tree as a JSON array; its length, 0 without a ribbon. They are those of
/// [`uui_platform_web::access::lines`], each with its `surface`, and with the `tab`, the `group` or the number `n` it is of.
#[unsafe(no_mangle)]
pub extern "C" fn uui_access(id: usize) -> usize {
    say(|p, out| {
        if let Some(Some(s)) = p.stages.get_mut(id) {
            s.write_access(out, &mut p.numbers, id);
        }
    })
}
