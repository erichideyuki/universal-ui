// SPDX-License-Identifier: MPL-2.0

//! What the page tells, by numbers: the tables here and those of the script are the
//! same, in the same order.

use uui_core::{AccessAction, AccessNode, Button, Cursor, Key, Mods, Ui};

/// The keys with a name, in the order of the page's table.
pub const KEYS: [Key; 14] = [
    Key::Enter, Key::Space, Key::Escape, Key::Tab, Key::Left, Key::Right, Key::Up, Key::Down, Key::Home, Key::End, Key::PageUp,
    Key::PageDown, Key::Backspace, Key::Delete,
];

/// The key of a code: the place in [`KEYS`], 100 + n for Fn, or 1000 + a character for
/// a letter. `None` for the others.
pub fn key(code: u32) -> Option<Key> {
    match code {
        0..=13 => Some(KEYS[code as usize]),
        101..=112 => Some(Key::Function((code - 100) as u8)),
        1000.. => Some(Key::Letter(char::from_u32(code - 1000).unwrap_or(' '))),
        _ => None,
    }
}

/// The modifiers: 1 Shift, 2 Ctrl, 4 Alt, 8 Meta.
pub fn mods(bits: u32) -> Mods {
    Mods { shift: bits & 1 != 0, ctrl: bits & 2 != 0, alt: bits & 4 != 0, meta: bits & 8 != 0 }
}

/// A key goes down, by its code. 0 when nothing used it; for Tab, when the
/// focus goes on to the next element of the page. 1 when something did.
///
/// 2 is a space that was used and is still to be typed, because the focus stayed
/// where it was: a real field types it by itself, and for the rest it goes to
/// [`Ui::type_char`].
pub fn press(ui: &mut Ui, code: u32, modifiers: u32) -> u32 {
    let (Some(key), mods) = (key(code), mods(modifiers)) else { return 0 };
    if key == Key::Tab {
        return ui.tab(mods.shift).into();
    }
    let focus = ui.focus();
    let used = ui.key(key, mods);
    let types = key == Key::Space && !(mods.ctrl || mods.alt || mods.meta) && ui.focus() == focus;
    u32::from(used) + u32::from(used && types)
}

/// The pointer: 0 move, 1 main button down, 2 up, 3 leave, 4 secondary down.
pub fn pointer(ui: &mut Ui, kind: u32, x: i32, y: i32, count: u8, modifiers: u32) {
    match kind {
        0 => ui.pointer_move(x, y),
        1 => ui.pointer_down(x, y, count, Button::Main, mods(modifiers)),
        2 => ui.pointer_up(x, y),
        3 => ui.pointer_leave(),
        _ => ui.pointer_down(x, y, count, Button::Secondary, mods(modifiers)),
    }
}

/// The shape of the pointer, as an index of the page's table.
pub fn cursor(shape: Cursor) -> u32 {
    match shape {
        Cursor::Hand => 1,
        Cursor::Text => 2,
        Cursor::SizeHorizontal => 3,
        Cursor::SizeVertical => 4,
        Cursor::SizeDown => 5,
        Cursor::SizeUp => 6,
        Cursor::Move => 7,
        _ => 0,
    }
}

/// What assistive technology asks: 0 focus, 1 activate, 2 increase, 3 decrease, 4 the
/// number `value`, 5 expand, 6 collapse, 7 reveal.
pub fn action(number: u32, value: i32) -> AccessAction {
    match number {
        0 => AccessAction::Focus,
        1 => AccessAction::Activate,
        2 => AccessAction::Increase,
        3 => AccessAction::Decrease,
        4 => AccessAction::SetValue(value),
        5 => AccessAction::Expand,
        6 => AccessAction::Collapse,
        _ => AccessAction::Reveal,
    }
}

/// Does an [`action`] on a line of the tree as it was told last. True when it was done.
pub fn ask(ui: &mut Ui, told: &[AccessNode], line: usize, number: u32, value: i32) -> bool {
    told.get(line).is_some_and(|n| ui.access_do(n.id, n.item, action(number, value)))
}

/// Milliseconds until the next tick that matters, or -1.
pub fn wake(ui: &Ui) -> i32 {
    ui.next_wake().map_or(-1, |t| t.wrapping_sub(ui.env.clock).cast_signed().max(0))
}
