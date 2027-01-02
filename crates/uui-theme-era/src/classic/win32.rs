// SPDX-License-Identifier: MPL-2.0

//! The flat colours of the 10/11 controls and the drawings only that look has.
//!
//! Each [`Tone`] is a flat fill or a line read on a Windows 11 host through its
//! public interface (`ORIGEM-classic.md`, "Colours read on the host"). It is
//! used as it is while the colour it belongs to is that of the system; when the
//! app or the caller changes that colour, the tone is made again from it.

use uui_scene::shape::{Corners, centred, inset, intersect, is_empty, mix};
use uui_scene::{fit, mid};
use uui_theme::{ButtonKind, ColorRef, ColorRole, Common, Corner, Place, Rect, Rgb, State, Style, Target};

use crate::pixel::switch_block;

use super::{Classic, index::*};

/// The colour of the system a tone goes with.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Base {
    /// The accent, `COLOR_HIGHLIGHT` by default.
    Accent,
    /// `COLOR_3DFACE`.
    Face,
    /// `COLOR_WINDOW`.
    View,
    /// Separators; `COLOR_3DSHADOW` by default.
    Line,
}

/// A colour read on the host and how to make it again from another base: `share`
/// of 255 towards the paper (positive) or the ink (negative), which are white and
/// black with the colours of the system.
#[derive(Clone, Copy)]
pub(super) struct Tone {
    value: Rgb,
    base: Base,
    share: i16,
}

const fn tone(value: Rgb, base: Base, share: i16) -> Tone {
    Tone { value, base, share }
}

// BUTTON, push button
const BUTTON: Tone = tone(0xFDFDFD, Base::Face, 0);
const BUTTON_EDGE: Tone = tone(0xD0D0D0, Base::Face, -34);
const BUTTON_FOOT: Tone = tone(0xBABABA, Base::Face, -57);
const BUTTON_HOT: Tone = tone(0xE0EEF9, Base::Accent, 225);
const BUTTON_PUSHED: Tone = tone(0xCCE4F7, Base::Accent, 204);
const BUTTON_PUSHED_EDGE: Tone = tone(0x005499, Base::Accent, -72);
const BUTTON_OFF: Tone = tone(0xF9F9F9, Base::Face, 0);
const BUTTON_OFF_EDGE: Tone = tone(0xE9E9E9, Base::Face, -8);
/// The line of what is pointed at, chosen or focused.
pub(super) const EDGE: Tone = tone(0x0078D4, Base::Accent, 0);
const EDGE_FOOT: Tone = tone(0x006BBE, Base::Accent, -26);
// BUTTON, check box and radio button
pub(super) const BOX: Tone = tone(0xF3F3F3, Base::View, 0);
const BOX_HOT: Tone = tone(0xEAEAEA, Base::View, -20);
pub(super) const BOX_PUSHED: Tone = tone(0xE2E2E2, Base::View, -29);
const BOX_OFF: Tone = tone(0xF9F9F9, Base::View, -6);
const BOX_EDGE: Tone = tone(0x626262, Base::Face, -150);
/// The line of a mark that is held or off, and the fill of one that is on and off.
pub(super) const MARK_OFF: Tone = tone(0xC3C3C3, Base::Face, -48);
const MARK: Tone = tone(0x005FB8, Base::Accent, 0);
const MARK_HOT: Tone = tone(0x196EBF, Base::Accent, 26);
const MARK_PUSHED: Tone = tone(0x327EC5, Base::Accent, 51);
/// BUTTON, group box: the one line around things. Our cards have it too.
pub(super) const GROUP: Tone = tone(0xDCDCDC, Base::Line, 0);
// EDIT, the text box: quiet sides and a line at the foot
const TEXT_EDGE: Tone = tone(0xECECEC, Base::Face, -4);
const TEXT_FOOT: Tone = tone(0x838383, Base::Face, -116);
const TEXT_ON_FOOT: Tone = tone(0x0067C0, Base::Accent, -36);
const TEXT_OFF_FOOT: Tone = tone(0xEDEDED, Base::Face, -3);
// COMBOBOX, border and drop button
pub(super) const FIELD_EDGE: Tone = tone(0x8D8D8D, Base::Face, -105);
const FIELD_OFF_EDGE: Tone = tone(0xC8C8C8, Base::Face, -42);
const DROP_HOT: Tone = tone(0xE5F1FB, Base::Accent, 230);
const DROP_EDGE: Tone = tone(0x005FB7, Base::Accent, -51);
// COMBOBOX, the list that cannot be edited (`CP_READONLY`)
const LIST_EDGE: Tone = tone(0xD2D2D2, Base::Face, -32);
const LIST_FOOT: Tone = tone(0xBCBCBC, Base::Face, -55);
const LIST_HOT_FOOT: Tone = tone(0x006CBE, Base::Accent, -26);
const LIST_OFF: Tone = tone(0xFAFAFA, Base::Face, 0);
const LIST_OFF_EDGE: Tone = tone(0xEAEAEA, Base::Face, -7);
// SPIN
const SPIN: Tone = tone(0xFAFAFA, Base::Face, 0);
const SPIN_EDGE: Tone = tone(0xD2D2D2, Base::Face, -34);
// Explorer list and tree, tool bar, calendar
/// Under the pointer.
pub(super) const ROW_HOT: Tone = tone(0xE5F3FF, Base::Accent, 230);
/// Chosen.
pub(super) const ROW_ON: Tone = tone(0xCCE8FF, Base::Accent, 204);
/// The line of a tool button held or on.
const TOOL_EDGE: Tone = tone(0x99D1FF, Base::Accent, 153);
const ROW_IDLE: Tone = tone(0xD9D9D9, Base::View, -38);
const ROW_IDLE_EDGE: Tone = tone(0x949494, Base::View, -107);
const TODAY: Tone = tone(0x0066CC, Base::Accent, 0);
// HEADER
const HEADER_HOT: Tone = tone(0xD9EBF9, Base::Accent, 217);
const HEADER_PUSHED: Tone = tone(0xBCDCF4, Base::Accent, 188);
/// TAB, HEADER, MENU and TOOLTIP: the quietest line.
pub(super) const HAIR: Tone = tone(0xE5E5E5, Base::Line, 0);
/// STATUS and MENU: separators.
pub(super) const SEPARATOR: Tone = tone(0xD7D7D7, Base::Line, 0);
// TAB
pub(super) const TAB: Tone = tone(0xF3F3F3, Base::Face, 0);
const TAB_HOT: Tone = tone(0xEDEDED, Base::Face, -8);
/// The current tab and the panel under it.
pub(super) const TAB_ON: Tone = tone(0xF9F9F9, Base::Face, 0);
// MENU
/// The fill of a popup menu.
pub(super) const MENU_BACK: Tone = tone(0xF9F9F9, Base::Face, 0);
/// The item under the pointer: what the host blends over [`MENU_BACK`].
pub(super) const MENU_LIT: Tone = tone(0x95CDFB, Base::Accent, 153);
/// TOOLTIP.
pub(super) const TIP: Tone = tone(0xF9F9F9, Base::View, 0);
// PROGRESS
/// The filled part.
pub(super) const DONE: Tone = tone(0x0F7B0F, Base::Accent, 0);
/// The part to do.
pub(super) const TO_DO: Tone = tone(0xE6E6E6, Base::Face, -10);
const PROGRESS_EDGE: Tone = tone(0xBCBCBC, Base::Face, -55);
// TRACKBAR
const CHANNEL: Tone = tone(0xE7EAEA, Base::Face, -8);
const CHANNEL_EDGE: Tone = tone(0xD6D6D6, Base::Face, -27);
const THUMB: Tone = tone(0x007AD9, Base::Accent, 0);
const THUMB_HOT: Tone = tone(0x171717, Base::Face, -230);
const THUMB_PUSHED: Tone = tone(0xCCCCCC, Base::Face, -38);
// SCROLLBAR
const SCROLL: Tone = tone(0xF0F0F0, Base::Face, 0);
/// The arrows and the thumb with the pointer over the bar.
const SCROLL_INK: Tone = tone(0x858585, Base::Face, -113);
/// An arrow under the pointer; the thumb too (ours).
const SCROLL_HOT: Tone = tone(0x666666, Base::Face, -146);
const SCROLL_OFF: Tone = tone(0xA4A4A4, Base::Face, -81);
/// COLOR_HOTLIGHT.
pub(super) const LINK: Rgb = 0x0066CC;

// those of 10, where they are others ([`Classic::square`])
const SQUARE: Tone = tone(0xE1E1E1, Base::Face, 24);
const SQUARE_EDGE: Tone = tone(0xADADAD, Base::Face, -62);
const SQUARE_OFF: Tone = tone(0xCCCCCC, Base::Face, 12);
const SQUARE_OFF_EDGE: Tone = tone(0xBFBFBF, Base::Face, -38);
const SQUARE_FIELD: Tone = tone(0x7A7A7A, Base::Face, -110);
const SQUARE_FIELD_HOT: Tone = tone(0x171717, Base::Face, -180);

/// Whether white is read on it better than black.
pub(super) fn is_dark(c: Rgb) -> bool {
    (c >> 16 & 0xFF) * 299 + (c >> 8 & 0xFF) * 587 + (c & 0xFF) * 114 < 128_000
}

impl Classic {
    /// Whether the colours in use are dark: Win32 has no table for that, so it
    /// is the app or the caller that gives them.
    pub(super) fn night(&self, colors: &[ColorRef]) -> bool {
        is_dark(self.ground(colors))
    }

    /// A tone with the colours in use. One made again goes towards the ink of
    /// its ground to stand out from it, and a wash of the accent towards the
    /// colour of the contents, so that the text on it can still be read.
    pub(super) fn tint(&self, colors: &[ColorRef], tone: Tone) -> Rgb {
        // the tones are those of the light table, whatever the theme has
        let usual = |i: usize, now: Rgb| now == uui_theme::rgb(super::W10_COLORS[i]);
        let ink = |ground: Rgb| if is_dark(ground) { 0x00FF_FFFF } else { 0 };
        let (now, towards, known) = match tone.base {
            Base::Accent => {
                let (accent, view) = (self.accent(colors), self.c(colors, WINDOW));
                let same = match tone.share {
                    0 => true,
                    1.. => usual(WINDOW, view),
                    _ => !is_dark(view),
                };
                (accent, if tone.share < 0 { ink(view) } else { view }, same && usual(HIGHLIGHT, accent))
            }
            Base::Line => {
                if let Some(line) = self.tuned(ColorRole::Line) {
                    return line;
                }
                let (line, face) = (self.c(colors, SHADOW), self.c(colors, FACE));
                if usual(SHADOW, line) && is_dark(face) {
                    return mix(face, 0x00FF_FFFF, 48);
                }
                (line, line, usual(SHADOW, line))
            }
            Base::Face | Base::View => {
                let i = if tone.base == Base::Face { FACE } else { WINDOW };
                let ground = self.c(colors, i);
                (ground, if tone.share < 0 { ink(ground) } else { 0x00FF_FFFF }, usual(i, ground))
            }
        };
        if known { tone.value } else { mix(now, towards, tone.share.unsigned_abs() as u8) }
    }

    fn tone_box(&self, t: &mut dyn Target, r: Rect, corners: Corners, (face, edge): (Tone, Tone), colors: &[ColorRef]) {
        self.boxed(t, r, corners, self.tint(colors, face), self.tint(colors, edge));
    }

    /// The visible box of a push button: the host leaves one pixel around it.
    pub(super) fn button_box(&self, r: Rect) -> Rect {
        if self.flat() && r[2] - r[0] > 4 && r[3] - r[1] > 4 { inset(r, self.stroke(1)) } else { r }
    }

    /// A push button: a line around a light face, darker at the foot.
    pub(super) fn push10(&self, t: &mut dyn Target, r: Rect, corners: Corners, state: State, colors: &[ColorRef]) {
        let s = self.stroke(1);
        let (face, edge, foot) = if self.square && !state.has(State::PUSHED) {
            let (face, edge) = match () {
                () if state.has(State::DISABLED) => (SQUARE_OFF, SQUARE_OFF_EDGE),
                () if state.has(State::HOT) => (BUTTON_HOT, EDGE),
                () if state.has(State::DEFAULT) || state.has(State::FOCUSED) => (SQUARE, EDGE),
                () => (SQUARE, SQUARE_EDGE),
            };
            (face, edge, edge)
        } else if state.has(State::DISABLED) {
            (BUTTON_OFF, BUTTON_OFF_EDGE, BUTTON_OFF_EDGE)
        } else if state.has(State::PUSHED) {
            (BUTTON_PUSHED, BUTTON_PUSHED_EDGE, BUTTON_PUSHED_EDGE)
        } else if state.has(State::HOT) {
            (BUTTON_HOT, EDGE, EDGE_FOOT)
        } else if state.has(State::DEFAULT) || state.has(State::FOCUSED) {
            (BUTTON, EDGE, EDGE_FOOT)
        } else {
            (BUTTON, BUTTON_EDGE, BUTTON_FOOT)
        };
        self.tone_box(t, r, corners, (face, edge), colors);
        let (a, b) = (r[0] + corners.bl, r[2] - corners.br);
        if a < b {
            t.fill([a, r[3] - s, b, r[3]], self.tint(colors, foot));
        }
    }

    /// A button that stays in, of ours: one that is on looks held. Neighbours
    /// share the line between them.
    pub(super) fn latch10(&self, t: &mut dyn Target, r: Rect, corners: Corners, joined: bool, state: State, colors: &[ColorRef]) {
        let on = state.has(State::SELECTED) || state.has(State::CHECKED);
        let clip = t.clip();
        let (s, off) = (self.stroke(1), state.has(State::DISABLED));
        t.set_clip(intersect(clip, r));
        let wide = [r[0] - if joined && !on { s } else { 0 }, r[1], r[2], r[3]];
        if on && off {
            self.tone_box(t, wide, corners, (BUTTON_OFF_EDGE, MARK_OFF), colors);
        } else {
            self.push10(t, wide, corners, state.without(State::FOCUSED).when(on, State::PUSHED), colors);
        }
        t.set_clip(clip);
    }

    /// The fill and the line of a check box or a radio button.
    pub(super) fn mark10(&self, state: State, colors: &[ColorRef]) -> (Rgb, Rgb) {
        let on = state.has(State::CHECKED) || state.has(State::MIXED);
        let (off, pushed, hot) = (state.has(State::DISABLED), state.has(State::PUSHED), state.has(State::HOT));
        let (fill, edge) = match (on, off, pushed, hot) {
            (true, true, ..) => (MARK_OFF, MARK_OFF),
            (true, _, true, _) => (MARK_PUSHED, MARK_PUSHED),
            (true, _, _, true) => (MARK_HOT, MARK_HOT),
            (true, ..) => (MARK, MARK),
            (_, true, ..) => (BOX_OFF, MARK_OFF),
            (_, _, true, _) => (BOX_PUSHED, MARK_OFF),
            (_, _, _, true) => (BOX_HOT, BOX_EDGE),
            _ => (BOX, BOX_EDGE),
        };
        (self.tint(colors, fill), self.tint(colors, edge))
    }

    /// The frame of a text box: the line at the foot is the one that shows, and
    /// the focus makes it thicker.
    pub(super) fn text_frame10(&self, t: &mut dyn Target, r: Rect, state: State, colors: &[ColorRef]) {
        if self.square {
            let edge = match () {
                () if state.has(State::DISABLED) => SQUARE_OFF_EDGE,
                () if state.has(State::FOCUSED) => EDGE,
                () if state.has(State::HOT) => SQUARE_FIELD_HOT,
                () => SQUARE_FIELD,
            };
            return self.frame(t, r, Corners::NONE, self.tint(colors, edge));
        }
        let (foot, thick) = if state.has(State::DISABLED) {
            (TEXT_OFF_FOOT, 1)
        } else if state.has(State::FOCUSED) {
            (TEXT_ON_FOOT, 2)
        } else {
            (TEXT_FOOT, 1)
        };
        let (corners, old) = (self.corners(Corner::Field), t.clip());
        let y = (r[3] - self.stroke(thick)).max(r[1]);
        let mut within = |part: Rect, draw: &dyn Fn(&mut dyn Target)| {
            let clip = intersect(old, part);
            if !is_empty(clip) {
                t.set_clip(clip);
                draw(t);
            }
        };
        within([r[0], r[1], r[2], y], &|t| self.frame(t, r, corners, self.tint(colors, TEXT_EDGE)));
        within([r[0], y, r[2], r[3]], &|t| self.round(t, r, corners, self.tint(colors, foot)));
        t.set_clip(old);
    }

    /// The line of a combo box that can be edited, whole on the four sides, and
    /// of a list.
    pub(super) fn box_edge10(&self, state: State, colors: &[ColorRef]) -> Rgb {
        self.tint(
            colors,
            if state.has(State::DISABLED) {
                FIELD_OFF_EDGE
            } else if state.has(State::FOCUSED) {
                EDGE
            } else {
                FIELD_EDGE
            },
        )
    }

    /// The end of a combo box: a sign in the field until it is used. The line
    /// of the field is around it, so only the one on its left is drawn.
    pub(super) fn drop10(&self, t: &mut dyn Target, r: Rect, state: State, colors: &[ColorRef]) {
        let (face, edge) = match (state.has(State::PUSHED), state.has(State::HOT)) {
            _ if state.has(State::DISABLED) => return,
            (true, _) => (BUTTON_PUSHED, DROP_EDGE),
            (_, true) => (DROP_HOT, EDGE),
            _ => return,
        };
        let s = self.stroke(1);
        self.round(t, r, Corners::right(self.corners(Corner::Field).inner(s).tr), self.tint(colors, face));
        t.fill([r[0], r[1], r[0] + s, r[3]], self.tint(colors, edge));
    }

    /// The closed face of a list that cannot be edited: a push button without
    /// the pixel around it, which stays held while the list is open.
    pub(super) fn select10(&self, t: &mut dyn Target, r: Rect, state: State, colors: &[ColorRef]) {
        let s = self.stroke(1);
        let (face, edge, foot) = if state.has(State::DISABLED) {
            (LIST_OFF, LIST_OFF_EDGE, LIST_OFF_EDGE)
        } else if state.has(State::PUSHED) || state.has(State::OPEN) {
            (BUTTON_PUSHED, DROP_EDGE, DROP_EDGE)
        } else if state.has(State::HOT) {
            (DROP_HOT, EDGE, LIST_HOT_FOOT)
        } else {
            (BUTTON, LIST_EDGE, LIST_FOOT)
        };
        let (face, edge, foot) = if self.square && !state.has(State::HOT) && !state.has(State::PUSHED) && !state.has(State::OPEN) { (SQUARE, SQUARE_EDGE, SQUARE_EDGE) } else { (face, edge, foot) };
        let corners = self.corners(Corner::Field);
        self.tone_box(t, r, corners, (face, edge), colors);
        let (a, b) = (r[0] + corners.bl, r[2] - corners.br);
        if a < b {
            t.fill([a, r[3] - s, b, r[3]], self.tint(colors, foot));
        }
        if state.has(State::ERROR) && !state.has(State::DISABLED) {
            self.frame(t, r, corners, self.color(ColorRole::Error));
        }
    }

    /// One of the two buttons of a number.
    pub(super) fn spin10(&self, t: &mut dyn Target, r: Rect, state: State, colors: &[ColorRef]) {
        let look = if state.has(State::DISABLED) {
            (TAB, HAIR)
        } else if state.has(State::PUSHED) {
            (BUTTON_PUSHED, DROP_EDGE)
        } else if state.has(State::HOT) {
            (DROP_HOT, EDGE)
        } else {
            (SPIN, SPIN_EDGE)
        };
        let corners = Corners::all(self.px(1));
        self.tone_box(t, r, corners, look, colors);
    }

    /// The kinds of button the common controls do not have.
    pub(super) fn kind10(&self, t: &mut dyn Target, r: Rect, kind: ButtonKind, corners: Corners, state: State, colors: &[ColorRef]) {
        let (on, pushed, hot) = (state.has(State::CHECKED), state.has(State::PUSHED), state.has(State::HOT));
        let off = state.has(State::DISABLED);
        match kind {
            ButtonKind::Standard | ButtonKind::Text => self.tool10(t, r, corners, state, colors),
            ButtonKind::Elevated => {
                if !off && !pushed && !on {
                    // a shadow of one line, in the room the host leaves around a button
                    let (s, ground) = (self.stroke(1), self.ground(colors));
                    self.round(t, [r[0], r[1] + s, r[2], r[3] + s], corners, mix(ground, self.c(colors, MENU_TEXT), 48));
                }
                self.push10(t, r, corners, state.when(on, State::PUSHED).without(State::FOCUSED), colors);
            }
            _ if off => self.tone_box(t, r, corners, (BUTTON_OFF, BUTTON_OFF_EDGE), colors),
            ButtonKind::Filled => {
                let tone = if pushed { MARK_PUSHED } else if hot { MARK_HOT } else { MARK };
                self.round(t, r, corners, self.tint(colors, tone));
            }
            ButtonKind::Tonal => {
                let tone = if pushed || on { HEADER_PUSHED } else if hot { BUTTON_HOT } else { BUTTON_PUSHED };
                self.round(t, r, corners, self.tint(colors, tone));
            }
            ButtonKind::Outlined if on => self.tone_box(t, r, corners, (ROW_ON, TOOL_EDGE), colors),
            ButtonKind::Outlined => {
                let (face, line) = if pushed {
                    (self.tint(colors, BOX_PUSHED), BUTTON_PUSHED_EDGE)
                } else if hot {
                    (self.tint(colors, BOX), EDGE)
                } else {
                    (self.c(colors, WINDOW), BUTTON_EDGE)
                };
                self.boxed(t, r, corners, face, self.tint(colors, line));
            }
        }
    }

    /// A tool button: nothing at rest.
    pub(super) fn tool10(&self, t: &mut dyn Target, r: Rect, corners: Corners, state: State, colors: &[ColorRef]) {
        let on = state.has(State::CHECKED) || state.has(State::SELECTED);
        if state.has(State::DISABLED) {
            if on {
                self.tone_box(t, r, corners, (BUTTON_OFF_EDGE, MARK_OFF), colors);
            }
        } else if on || state.has(State::PUSHED) {
            self.tone_box(t, r, corners, (ROW_ON, TOOL_EDGE), colors);
        } else if state.has(State::HOT) {
            self.tone_box(t, r, corners, (ROW_HOT, ROW_ON), colors);
        }
    }

    /// The highlight of a row. A list that does not have the focus keeps a grey
    /// one; the items of a side bar are always those of the current page.
    pub(super) fn row10(&self, t: &mut dyn Target, r: Rect, corner: Corner, part: Common, state: State, colors: &[ColorRef]) {
        let corners = self.corners(corner);
        let off = state.has(State::DISABLED);
        if state.has(State::SELECTED) {
            let list = matches!(part, Common::ListRow | Common::CalendarDay);
            if let Some(fill) = self.tuned(ColorRole::Selection) {
                self.round(t, r, corners, fill);
            } else if !list && !off {
                // the current page: a quiet grey with a mark of the accent
                self.round(t, r, corners, self.tint(colors, BOX_PUSHED));
                let (h, w) = (fit(r[3] - r[1], self.tune.scale.px16(16)), self.px(3));
                let y = mid(r[1], r[3], h);
                self.round(t, [r[0], y, r[0] + w, y + h], Corners::FULL, self.tint(colors, EDGE));
            } else if off || !state.has(State::EMPHASIZED) {
                self.tone_box(t, r, corners, (ROW_IDLE, ROW_IDLE_EDGE), colors);
            } else {
                self.tone_box(t, r, corners, (ROW_ON, EDGE), colors);
            }
        } else if state.has(State::HOT) && !off {
            self.round(t, r, corners, self.tint(colors, ROW_HOT));
        }
        if part == Common::CalendarDay && state.has(State::DEFAULT) {
            self.frame(t, r, corners, self.tint(colors, TODAY));
        }
    }

    pub(super) fn header10(&self, t: &mut dyn Target, r: Rect, last: bool, state: State, colors: &[ColorRef]) {
        let used = |s| state.has(s) && !state.has(State::DISABLED);
        let fill = if used(State::PUSHED) {
            self.tint(colors, HEADER_PUSHED)
        } else if used(State::HOT) {
            self.tint(colors, HEADER_HOT)
        } else {
            self.c(colors, WINDOW)
        };
        t.fill(r, fill);
        if !last {
            t.fill([r[2] - self.stroke(1), r[1], r[2], r[3]], self.tint(colors, HAIR));
        }
    }

    /// A tab; the current one is taller and open to its panel.
    pub(super) fn tab10(&self, t: &mut dyn Target, r: Rect, place: Place, state: State, colors: &[ColorRef]) {
        let s = self.stroke(1);
        let on = state.has(State::SELECTED);
        let r = if on { r } else { [r[0], r[1] + self.px(2), r[2], r[3] - s] };
        let face = if on {
            TAB_ON
        } else if state.has(State::HOT) && !state.has(State::DISABLED) {
            TAB_HOT
        } else {
            TAB
        };
        let line = self.tint(colors, HAIR);
        t.fill(r, self.tint(colors, face));
        t.fill([r[0], r[1], r[2], r[1] + s], line);
        // one line between two tabs: the chosen one has both of its own
        if on || !state.has(State::AFTER_SELECTED) {
            t.fill([r[0], r[1], r[0] + s, r[3]], line);
        }
        if on || place.is_last() {
            t.fill([r[2] - s, r[1], r[2], r[3]], line);
        }
    }

    pub(super) fn progress10(&self, t: &mut dyn Target, r: Rect, room: Rect, (from, to): (i32, i32), off: bool, colors: &[ColorRef]) {
        self.tone_box(t, r, Corners::NONE, (TO_DO, PROGRESS_EDGE), colors);
        let fill = [room[0] + from, room[1], (room[0] + to).min(room[2]), room[3]];
        t.fill(fill, self.tint(colors, if off { MARK_OFF } else { DONE }));
    }

    /// The groove of a slider; the common controls do not fill the part before
    /// the thumb.
    pub(super) fn channel10(&self, t: &mut dyn Target, r: Rect, colors: &[ColorRef]) {
        self.tone_box(t, r, Corners::NONE, (CHANNEL, CHANNEL_EDGE), colors);
    }

    /// The thumb of a slider with ticks on both sides or none: a rectangle.
    pub(super) fn thumb10(&self, t: &mut dyn Target, r: Rect, state: State, colors: &[ColorRef]) {
        let fill = if state.has(State::DISABLED) || state.has(State::PUSHED) {
            THUMB_PUSHED
        } else if state.has(State::HOT) {
            THUMB_HOT
        } else {
            THUMB
        };
        t.fill(r, self.tint(colors, fill));
        if state.has(State::FOCUSED) && !state.has(State::DISABLED) {
            self.dots(t, inset(r, 2 * self.stroke(1)), if state.has(State::PUSHED) { self.c(colors, WINDOW_TEXT) } else { self.on_accent(colors) });
        }
    }

    /// A title of the menu bar: a shade over whatever the bar is on.
    pub(super) fn menu_title10(&self, t: &mut dyn Target, r: Rect, state: State, colors: &[ColorRef]) {
        let shade = if state.has(State::OPEN) || state.has(State::SELECTED) || state.has(State::PUSHED) {
            20
        } else if state.has(State::HOT) {
            10
        } else {
            return;
        };
        self.round(t, r, self.corners(Corner::IconButton), mix(self.ground(colors), self.c(colors, MENU_TEXT), shade));
    }

    /// Our switch: a check box twice as wide with a block that slides in it.
    pub(super) fn switch10(&self, t: &mut dyn Target, r: Rect, position: u16, state: State, colors: &[ColorRef]) {
        let on = position >= 500;
        let corners = self.corners(Corner::Check);
        let (fill, edge) = self.mark10(state.without(State::CHECKED.with(State::MIXED)).when(on, State::CHECKED), colors);
        self.boxed(t, r, corners, fill, edge);
        let block = switch_block(r, 3 * self.stroke(1), position);
        self.round(t, block, corners.inner(2 * self.stroke(1)), if on { self.on_accent(colors) } else { edge });
    }

    /// A card, which Win32 does not have: a group box with a white face, that
    /// takes the look of a list item when it is used.
    pub(super) fn card10(&self, t: &mut dyn Target, r: Rect, filled: bool, state: State, colors: &[ColorRef]) {
        let corners = self.corners(Corner::Card);
        let edge = self.tint(colors, GROUP);
        if state.has(State::SELECTED) {
            let fill = self.tuned(ColorRole::Selection).unwrap_or(self.tint(colors, ROW_ON));
            self.boxed(t, r, corners, fill, self.tint(colors, EDGE));
        } else if state.has(State::HOT) && !state.has(State::DISABLED) {
            self.tone_box(t, r, corners, (ROW_HOT, TOOL_EDGE), colors);
        } else if filled {
            // told by its colour, darker than the windows and the navigation
            let face = mix(self.c(colors, WINDOW), self.c(colors, WINDOW_TEXT), 36);
            self.boxed(t, r, corners, face, face);
        } else {
            self.boxed(t, r, corners, self.c(colors, WINDOW), edge);
        }
    }

    /// The room of a scroll bar beside its content: the first line, of the
    /// colour of the content, keeps the two apart.
    pub(super) fn scroll_room(&self, r: Rect, vertical: bool) -> Rect {
        let s = self.stroke(1);
        if vertical { [r[0] + s, r[1], r[2], r[3]] } else { [r[0], r[1] + s, r[2], r[3]] }
    }

    /// The ground of a part of a scroll bar.
    pub(super) fn scroll_ground10(&self, t: &mut dyn Target, r: Rect, vertical: bool, held: bool, colors: &[ColorRef]) {
        let ground = self.tint(colors, SCROLL);
        t.fill(r, self.c(colors, WINDOW));
        t.fill(self.scroll_room(r, vertical), if held { mix(ground, 0, 26) } else { ground });
    }

    /// The colour of an arrow or of the thumb.
    pub(super) fn scroll_ink10(&self, state: State, colors: &[ColorRef]) -> Rgb {
        let ink = if state.has(State::DISABLED) {
            SCROLL_OFF
        } else if state.has(State::HOT) || state.has(State::PUSHED) {
            SCROLL_HOT
        } else {
            SCROLL_INK
        };
        self.tint(colors, ink)
    }

    /// Whether a scroll bar shows its arrows and its wide thumb: with the
    /// pointer over any part of it.
    pub(super) fn scroll_live(state: State) -> bool {
        state.has(State::NEAR) || state.has(State::HOT) || state.has(State::PUSHED)
    }

    /// The thumb: a rounded bar in the middle of its part, thin at rest.
    pub(super) fn scroll_thumb10(&self, t: &mut dyn Target, r: Rect, vertical: bool, state: State, colors: &[ColorRef]) {
        self.scroll_ground10(t, r, vertical, false, colors);
        if state.has(State::DISABLED) {
            return;
        }
        let room = self.scroll_room(r, vertical);
        let thick = self.tune.scale.px16(if Classic::scroll_live(state) { 6 } else { 2 });
        let bar = if vertical {
            centred(room, fit(room[2] - room[0], thick), room[3] - room[1])
        } else {
            centred(room, room[2] - room[0], fit(room[3] - room[1], thick))
        };
        self.round(t, bar, Corners::FULL, self.scroll_ink10(state, colors));
    }
}
