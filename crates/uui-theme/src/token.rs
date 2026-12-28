// SPDX-License-Identifier: MPL-2.0

//! Tokens: the names by which an app changes a theme without writing one.
//!
//! The names after Material 3 (`md.sys.color.primary`) go from the general to
//! the specific, with dots. The names here, `uui.*`, are the ones every theme
//! has; a theme may have more ([`crate::Style::own_tokens`]): the Material
//! theme takes the `md.*` names of Material 3. On the web a token is a CSS
//! variable, with the dots turned into hyphens: `--uui-size-button`.

use alloc::string::String;
use alloc::vec::Vec;

use crate::{ColorRole, Motion, Rgb, Scale, Size, TextRole};

/// The value of a token.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Value {
    /// A measure, in logical pixels; `i32::MAX` is "as round as possible".
    Px(i32),
    /// A colour, `0x00RRGGBB`.
    Color(Rgb),
    /// A plain number: a weight, a time in milliseconds, a share in
    /// thousandths, a step, on (1) or off (0).
    Number(i32),
    /// Whether something moves.
    Motion(Motion),
}

impl Value {
    /// Reads `12px`, `full`, `#6750A4`, `500`, `auto`, `on`, `off`, or a share
    /// as `0.08` or `8%` (80 thousandths; the whole numbers stay as they are).
    /// `None` when it is none of them.
    pub fn parse(text: &str) -> Option<Value> {
        let text = text.trim();
        if let Some(motion) = [Motion::Auto, Motion::On, Motion::Off].into_iter().find(|m| m.name() == text) {
            return Some(Value::Motion(motion));
        }
        if text == "full" {
            return Some(Value::Px(i32::MAX));
        }
        if let Some(hex) = text.strip_prefix('#') {
            let v = u32::from_str_radix(hex, 16).ok().filter(|_| !hex.starts_with('+'))?;
            return match hex.len() {
                6 => Some(Value::Color(v)),
                3 => Some(Value::Color([8, 4, 0].iter().fold(0, |c, s| (c << 8) | (((v >> s) & 15) * 17)))),
                _ => None,
            };
        }
        if let Some(px) = text.strip_suffix("px") {
            return px.trim().parse().ok().map(Value::Px);
        }
        // a share: as many thousandths in a percent as in a decimal
        let (text, one) = text.strip_suffix('%').map_or((text, 1000), |t| (t.trim_end(), 10));
        if let Some((whole, part)) = text.split_once('.') {
            let whole: i32 = if whole.is_empty() { 0 } else { whole.parse().ok()? };
            if part.is_empty() || part.len() > 6 || !part.bytes().all(|b| b.is_ascii_digit()) || whole < 0 {
                return None;
            }
            let thousandths = part.bytes().chain(*b"000").take(3).fold(0, |n, b| n * 10 + i32::from(b - b'0'));
            return whole.checked_mul(one)?.checked_add(thousandths * one / 1000).map(Value::Number);
        }
        let whole: i32 = text.parse().ok()?;
        Some(Value::Number(if one == 10 { whole.checked_mul(one)? } else { whole }))
    }
}

impl core::fmt::Display for Value {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Value::Px(i32::MAX) => f.write_str("full"),
            Value::Px(v) => write!(f, "{v}px"),
            Value::Color(c) => write!(f, "#{c:06X}"),
            Value::Number(v) => write!(f, "{v}"),
            Value::Motion(m) => f.write_str(m.name()),
        }
    }
}

macro_rules! listed {
    ($(#[$doc:meta])* $name:ident { $($(#[$item_doc:meta])* $item:ident = $text:literal),+ $(,)? }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum $name { $($(#[$item_doc])* $item),+ }

        impl $name {
            /// Every one, in order.
            pub const ALL: &'static [$name] = &[$($name::$item),+];

            /// Its part of the token name.
            pub const fn name(self) -> &'static str {
                match self { $($name::$item => $text),+ }
            }
        }
    };
}
pub(crate) use listed;

listed! {
    #[non_exhaustive]
    /// Corners a theme rounds.
    Corner {
        /// Buttons.
        Button = "button",
        /// Icon buttons.
        IconButton = "icon-button",
        /// Floating action button.
        Fab = "fab",
        /// Text fields and selects.
        Field = "field",
        /// Chips.
        Chip = "chip",
        /// Outer corners of a row of segments.
        Segment = "segment",
        /// The box of a check box.
        Check = "check",
        /// Cards and panels.
        Card = "card",
        /// Dialogs.
        Dialog = "dialog",
        /// Menus and drop-down lists.
        Menu = "menu",
        /// The highlight of a menu item.
        MenuItem = "menu-item",
        /// The highlight of a list row.
        Row = "row",
        /// The highlight of a side-bar item.
        SideItem = "side-item",
        /// Tooltips.
        Tooltip = "tooltip",
        /// Snackbars.
        Snackbar = "snackbar",
    }
}

listed! {
    #[non_exhaustive]
    /// What a theme may do less of on a weak machine or for a quieter look.
    /// The values are numbers; 0 is off.
    Effect {
        /// Shadows.
        Shadow = "shadow",
        /// The ripple of a press.
        Ripple = "ripple",
        /// Smooth corners, in place of hard ones.
        Smooth = "smooth",
        /// Surfaces that show, blurred, what is below them, in place of solid ones.
        Glass = "glass",
    }
}

listed! {
    #[non_exhaustive]
    /// The sorts of movement, each with a [`Motion`] of its own. What each is
    /// without movement is in `docs/motion.md`.
    Animation {
        /// What the pointer, the keyboard focus, an error or being disabled does to the colours of a control
        State = "state",
        /// The mark of a check box, a radio button or a switch
        Toggle = "toggle",
        /// The mark of what is chosen in a list, a row of tabs or segments, or a navigation
        Selection = "selection",
        /// The ripple of a press
        Ripple = "ripple",
        /// A control that changes its shape or its size
        Shape = "shape",
        /// Menus, lists, dialogs, side panels, messages and tooltips that open and close
        Open = "open",
        /// What unfolds in its place: an expander, a branch, a pane, the error of a field
        Expand = "expand",
        /// A label that floats out of a field, and the like
        Label = "label",
        /// Progress: the bar that grows and what is busy
        Progress = "progress",
        /// A scroll that glides, and a scroll bar that comes and goes
        Scroll = "scroll",
        /// The blink of a caret
        Caret = "caret",
    }
}

/// A token every theme has.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Token {
    /// `uui.size.*`: a measure.
    Size(Size),
    /// `uui.corner.*`: a corner radius.
    Corner(Corner),
    /// `uui.color.*`: a semantic colour.
    Color(ColorRole),
    /// `uui.text.*.size`: character height.
    TextSize(TextRole),
    /// `uui.text.*.line`: line height.
    TextLine(TextRole),
    /// `uui.text.*.weight`: weight.
    TextWeight(TextRole),
    /// `uui.effect.*`: how much of an effect.
    Effect(Effect),
    /// `uui.motion`: whether anything moves.
    Motion,
    /// `uui.motion.*`: whether one sort of movement does.
    Animation(Animation),
}

impl Token {
    /// Every token, group by group.
    pub fn all() -> impl Iterator<Item = Token> {
        let text = TextRole::ALL.iter().flat_map(|r| [Token::TextSize(*r), Token::TextLine(*r), Token::TextWeight(*r)]);
        Size::ALL.iter().map(|s| Token::Size(*s))
            .chain(Corner::ALL.iter().map(|c| Token::Corner(*c)))
            .chain(ColorRole::ALL.iter().map(|c| Token::Color(*c)))
            .chain(text)
            .chain(Effect::ALL.iter().map(|e| Token::Effect(*e)))
            .chain([Token::Motion])
            .chain(Animation::ALL.iter().map(|a| Token::Animation(*a)))
    }

    /// Its name: group, item and, for text, property.
    fn parts(self) -> [&'static str; 3] {
        match self {
            Token::Size(s) => ["size.", s.name(), ""],
            Token::Corner(c) => ["corner.", c.name(), ""],
            Token::Color(c) => ["color.", c.name(), ""],
            Token::TextSize(r) => ["text.", r.name(), ".size"],
            Token::TextLine(r) => ["text.", r.name(), ".line"],
            Token::TextWeight(r) => ["text.", r.name(), ".weight"],
            Token::Effect(e) => ["effect.", e.name(), ""],
            Token::Motion => ["motion", "", ""],
            Token::Animation(a) => ["motion.", a.name(), ""],
        }
    }

    /// Its name, as `uui.size.button`.
    pub fn name(self) -> String {
        let [group, item, property] = self.parts();
        ["uui.", group, item, property].concat()
    }

    /// The token with this name.
    pub fn parse(name: &str) -> Option<Token> {
        let rest = name.strip_prefix("uui.")?;
        Token::all().find(|t| {
            let [group, item, property] = t.parts();
            rest.strip_prefix(group).and_then(|r| r.strip_prefix(item)) == Some(property)
        })
    }

    /// It says whether something moves, and nothing of the look.
    pub const fn is_motion(self) -> bool {
        matches!(self, Token::Motion | Token::Animation(_))
    }

    /// Whether a value is of the kind of this token and in its limits.
    pub fn accepts(self, value: Value) -> bool {
        match (self, value) {
            (Token::Corner(_), Value::Px(v)) => v >= 0,
            (Token::Size(_), Value::Px(v)) => (0..=4096).contains(&v),
            (Token::TextSize(_) | Token::TextLine(_), Value::Px(v)) => (1..=512).contains(&v),
            (Token::TextWeight(_), Value::Number(v)) => (1..=1000).contains(&v),
            (Token::Effect(_), Value::Number(v)) => v >= 0,
            (Token::Color(_), Value::Color(_)) | (Token::Motion | Token::Animation(_), Value::Motion(_)) => true,
            _ => false,
        }
    }
}

/// What every theme keeps besides its own tables: the scale it paints at and
/// the tokens the app changed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tuning {
    /// Display pixels per logical pixel.
    pub scale: Scale,
    /// Sorted by token.
    set: Vec<(Token, Value)>,
}

impl Tuning {
    /// Nothing changed, one to one.
    pub const NEW: Tuning = Tuning { scale: Scale::ONE, set: Vec::new() };

    /// The value the app gave, if any.
    pub fn get(&self, token: Token) -> Option<Value> {
        // most apps change nothing, and this runs for every part painted
        if self.set.is_empty() {
            return None;
        }
        self.set.binary_search_by_key(&token, |s| s.0).ok().map(|i| self.set[i].1)
    }

    /// Changes a token, or gives the theme's value back with `None`. False when
    /// the value is of another kind.
    pub fn set(&mut self, token: Token, value: Option<Value>) -> bool {
        let at = self.set.binary_search_by_key(&token, |s| s.0);
        // as in CSS, a measure of zero needs no unit
        let value = match value {
            Some(Value::Number(0)) if matches!(token, Token::Size(_) | Token::Corner(_)) => Some(Value::Px(0)),
            // on and off as the other tokens have them
            Some(Value::Number(v @ 0..=1)) if token.is_motion() => Some(Value::Motion(if v == 1 { Motion::On } else { Motion::Off })),
            v => v,
        };
        match (at, value) {
            (_, Some(v)) if !token.accepts(v) => return false,
            (Ok(i), Some(v)) => self.set[i].1 = v,
            (Err(i), Some(v)) => self.set.insert(i, (token, v)),
            (Ok(i), None) => _ = self.set.remove(i),
            (Err(_), None) => {}
        }
        true
    }

    /// The measure or number of a token, or the theme's own.
    pub fn or(&self, token: Token, own: i32) -> i32 {
        match self.get(token) {
            Some(Value::Px(v) | Value::Number(v)) => v,
            _ => own,
        }
    }

    /// The colour of a role, or the theme's own.
    pub fn color_or(&self, role: ColorRole, own: Rgb) -> Rgb {
        match self.get(Token::Color(role)) {
            Some(Value::Color(c)) => c,
            _ => own,
        }
    }

    /// What the app said of a token of movement.
    pub fn motion(&self, token: Token) -> Motion {
        match self.get(token) {
            Some(Value::Motion(m)) => m,
            _ => Motion::Auto,
        }
    }

    /// Whether a sort of movement moves, when the system says `system`.
    pub fn moves(&self, animation: Animation, system: bool) -> bool {
        // asked for every part that is painted, and the tokens of movement are the last ones
        if self.set.last().is_none_or(|t| !t.0.is_motion()) { system } else { self.motion(Token::Animation(animation)).or(self.motion(Token::Motion).or(system)) }
    }

    /// Takes the tokens of movement of another, where it has none: they are of
    /// the user, and stay when the theme changes.
    pub fn keep_motion(&mut self, old: &Tuning) {
        for (token, value) in old.set.iter().filter(|(t, _)| t.is_motion()) {
            if self.get(*token).is_none() {
                self.set(*token, Some(*value));
            }
        }
    }

    /// The font of a role with what the app changed. A line the app did not
    /// change grows and shrinks with the letters, and always holds them.
    pub fn text_or(&self, role: TextRole, own: crate::TextStyle) -> crate::TextStyle {
        let own = crate::TextStyle { line: if own.line < own.size { own.size + own.size / 4 } else { own.line }, ..own };
        if !self.set.iter().any(|t| matches!(t.0, Token::TextSize(r) | Token::TextLine(r) | Token::TextWeight(r) if r == role)) {
            return own;
        }
        let size = self.or(Token::TextSize(role), own.size);
        let line = if size == own.size {
            own.line
        } else {
            (own.line * size + own.size - 1) / own.size.max(1)
        };
        crate::TextStyle {
            size,
            line: self.or(Token::TextLine(role), line.min(512)),
            weight: self.or(Token::TextWeight(role), i32::from(own.weight)) as u16,
            ..own
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_finds_its_token() {
        let mut names: Vec<String> = Token::all().map(Token::name).collect();
        for (t, name) in Token::all().zip(&names) {
            assert_eq!(Token::parse(name), Some(t), "{name}");
        }
        names.sort();
        assert!(names.windows(2).all(|w| w[0] != w[1]));
        assert_eq!(Token::parse("uui.size.buttons"), None);
        assert_eq!(Token::parse("uui.text.body"), None);
    }

    #[test]
    fn a_value_is_read_back() {
        for v in [Value::Px(12), Value::Px(i32::MAX), Value::Color(0x6750A4), Value::Number(500), Value::Motion(Motion::Auto), Value::Motion(Motion::On), Value::Motion(Motion::Off)] {
            assert_eq!(Value::parse(&alloc::format!("{v}")), Some(v));
        }
        assert_eq!(Value::parse("#fa0"), Some(Value::Color(0xFFAA00)));
        for (text, v) in [(" 0.08 ", 80), ("8%", 80), ("8 %", 80), ("12.5%", 125), ("100%", 1000), ("0%", 0)] {
            assert_eq!(Value::parse(text), Some(Value::Number(v)), "{text}");
        }
        for bad in ["", "px", "#12345", "#+12345", "red", "1.", "1.x", "-1.5", "9999999999", "%", "x%", "8%%", "9999999999%"] {
            assert_eq!(Value::parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn a_change_can_be_undone() {
        let mut t = Tuning::NEW;
        let button = Token::Size(Size::Button);
        assert!(t.set(button, Some(Value::Px(30))) && t.set(Token::Size(Size::Gap), Some(Value::Px(3))));
        assert_eq!((t.or(button, 24), t.or(Token::Size(Size::Row), 24)), (30, 24));
        assert!(!t.set(button, Some(Value::Color(0))) && !t.set(button, Some(Value::Px(-1))));
        assert!(t.set(button, None));
        assert_eq!(t.or(button, 24), 24);
        // zero needs no unit in a measure
        assert!(t.set(button, Value::parse("0")) && t.get(button) == Some(Value::Px(0)));
        assert!(!t.set(button, Value::parse("1")) && !t.set(Token::TextSize(TextRole::Body), Value::parse("0")));
    }

    /// `moves` looks only at the last token that is set, and `text_or` only for those of its role.
    #[test]
    fn a_shortcut_finds_the_token_wherever_the_others_are() {
        let mut all: Vec<Token> = Token::all().collect();
        all.sort();
        assert!(all.windows(2).all(|w| w[0].is_motion() <= w[1].is_motion()), "those of movement are the last");
        let value = |t: Token| ["off", "7px", "700", "#010203"].iter().filter_map(|v| Value::parse(v)).find(|v| t.accepts(*v)).unwrap();
        let own = crate::TextStyle { size: 12, line: 16, weight: 400, faces: &[], smooth: false };
        for one in &all {
            for other in &all {
                let mut t = Tuning::NEW;
                assert!(t.set(*one, Some(value(*one))) && t.set(*other, Some(value(*other))));
                let still = |a| [*one, *other].iter().any(|t| *t == Token::Motion || *t == Token::Animation(a));
                for a in Animation::ALL {
                    assert_eq!(t.moves(*a, true), !still(*a), "{one:?}, {other:?}, {a:?}");
                }
                for role in TextRole::ALL {
                    let has = |token| [*one, *other].contains(&token);
                    let got = t.text_or(*role, own);
                    let (size, line, weight) = (has(Token::TextSize(*role)), has(Token::TextLine(*role)), has(Token::TextWeight(*role)));
                    assert_eq!((got.size, got.weight), (if size { 7 } else { 12 }, if weight { 700 } else { 400 }), "{one:?}, {other:?}");
                    assert_eq!(got.line, if line { 7 } else if size { 10 } else { 16 }, "{one:?}, {other:?}");
                }
            }
        }
    }

    #[test]
    fn the_nearest_setting_of_movement_wins() {
        let (all, one) = (Token::parse("uui.motion").unwrap(), Token::parse("uui.motion.ripple").unwrap());
        let moves = |t: &Tuning, system| (t.moves(Animation::Ripple, system), t.moves(Animation::Open, system));
        let mut t = Tuning::NEW;
        assert_eq!((moves(&t, true), moves(&t, false)), ((true, true), (false, false)));
        // a token that has nothing to do with it
        t.set(Token::Size(Size::Gap), Some(Value::Px(3)));
        assert_eq!((moves(&t, true), moves(&t, false)), ((true, true), (false, false)));
        assert!(t.set(all, Value::parse("off")));
        assert_eq!(moves(&t, true), (false, false));
        assert!(t.set(one, Value::parse("on")));
        assert_eq!((moves(&t, true), moves(&t, false)), ((true, false), (true, false)));
        assert!(t.set(all, Value::parse("on")) && t.set(one, Value::parse("off")));
        assert_eq!((moves(&t, true), moves(&t, false)), ((false, true), (false, true)));
        assert!(t.set(one, Value::parse("auto")) && t.set(all, Value::parse("auto")));
        assert_eq!((moves(&t, true), moves(&t, false)), ((true, true), (false, false)));
        // as a number, and nothing else
        assert!(t.set(all, Value::parse("0")) && t.motion(all) == Motion::Off);
        assert!(t.set(all, Value::parse("1")) && t.motion(all) == Motion::On);
        assert!(!t.set(all, Value::parse("2")) && !t.set(all, Value::parse("1px")) && !t.set(Token::Size(Size::Gap), Value::parse("on")));
        let mut next = Tuning::NEW;
        next.set(one, Value::parse("on"));
        next.keep_motion(&t);
        assert_eq!((next.motion(all), next.motion(one), next.get(Token::Size(Size::Gap))), (Motion::On, Motion::On, None));
    }

    #[test]
    fn a_line_follows_its_letters() {
        let own = crate::TextStyle { faces: &["x"], size: 14, line: 20, weight: 400, smooth: true };
        let body = |t: &Tuning| { let s = t.text_or(TextRole::Body, own); (s.size, s.line) };
        let mut t = Tuning::NEW;
        t.set(Token::Size(Size::Gap), Some(Value::Px(3)));
        assert_eq!(body(&t), (14, 20));
        t.set(Token::TextSize(TextRole::Body), Some(Value::Px(28)));
        assert_eq!(body(&t), (28, 40));
        t.set(Token::TextSize(TextRole::Body), Some(Value::Px(7)));
        assert_eq!(body(&t), (7, 10));
        t.set(Token::TextLine(TextRole::Body), Some(Value::Px(24)));
        assert_eq!(body(&t), (7, 24));
        // a theme that changes only its letters by itself
        assert_eq!(Tuning::NEW.text_or(TextRole::Body, crate::TextStyle { size: 28, ..own }).line, 35);
    }
}
