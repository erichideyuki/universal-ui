// SPDX-License-Identifier: MPL-2.0

//! A colour of a style, in four bytes.

use uui_core::shape::mix;
use uui_core::{ColorRole, Env, Rgb};

/// A colour: a role of the theme (the recommended one) or a fixed one, with an
/// opacity.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Color(u32);

/// The value is the index of a role.
const ROLE: u32 = 1 << 31;

impl Color {
    /// Nothing is painted.
    pub const NONE: Color = Color(0);
    /// Not said.
    pub(crate) const UNSET: Color = Color(u32::MAX);

    /// Opacity in percent. A text is always opaque: its colour is mixed with
    /// that of the window.
    pub const fn alpha(self, percent: u8) -> Color {
        let a = if percent > 100 { 100 } else { percent } as u32;
        Color(self.0 & (ROLE | 0xFF_FFFF) | a << 24)
    }

    pub(crate) fn is_set(self) -> bool {
        self != Color::UNSET
    }

    pub(crate) fn or(self, other: Color) -> Color {
        if self.is_set() { self } else { other }
    }

    /// The colour in the theme in use, and its opacity up to 255.
    pub(crate) fn get(self, env: &Env) -> (Rgb, u8) {
        let value = self.0 & 0xFF_FFFF;
        let color = if self.0 & ROLE == 0 { value } else { ColorRole::ALL.get(value as usize).map_or(0, |r| env.style.color(*r)) };
        (color, ((self.0 >> 24 & 0x7F) * 255 / 100) as u8)
    }

    /// As the colour of a text.
    pub(crate) fn solid(self, env: &Env) -> Rgb {
        match self.get(env) {
            (color, 255) => color,
            (color, alpha) => mix(env.style.color(ColorRole::Window), color, alpha),
        }
    }

    /// The role, when it is one.
    pub(crate) fn role(self) -> Option<ColorRole> {
        (self.is_set() && self.0 & ROLE != 0).then(|| ColorRole::ALL.get((self.0 & 0xFF_FFFF) as usize).copied()).flatten()
    }
}

impl core::fmt::Debug for Color {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self.role() {
            Some(role) => write!(f, "{role:?}/{}", self.0 >> 24 & 0x7F),
            None => write!(f, "#{:06X}/{}", self.0 & 0xFF_FFFF, self.0 >> 24 & 0x7F),
        }
    }
}

/// A fixed colour, `0xRRGGBB`: the same in every theme.
pub const fn rgb(color: u32) -> Color {
    Color(color & 0xFF_FFFF).alpha(100)
}

impl From<ColorRole> for Color {
    fn from(role: ColorRole) -> Color {
        let at = ColorRole::ALL.iter().position(|r| *r == role).unwrap_or(0);
        Color(ROLE | at as u32).alpha(100)
    }
}

/// `ColorRole::Accent.alpha(20)`.
pub trait Alpha {
    /// The colour of the role with an opacity in percent.
    fn alpha(self, percent: u8) -> Color;
}

impl Alpha for ColorRole {
    fn alpha(self, percent: u8) -> Color {
        Color::from(self).alpha(percent)
    }
}
