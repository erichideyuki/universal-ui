// SPDX-License-Identifier: MPL-2.0

//! A length of a style, in two bytes.

use uui_core::{Env, Size};

/// A length: logical pixels, a share of the container, a measure of the theme
/// or automatic. A plain number is in logical pixels, and a [`Size`] is that
/// measure of the theme.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Len(i16);

/// Pixels go up to here; then come the shares, and then the measures.
const SHARES: i16 = 1 << 13;
/// The whole container. Halves, thirds, fifths, sixths and twelfths are exact.
const WHOLE: i32 = 12000;
/// Shares go up to twice the container.
const SIZES: i16 = SHARES + 2 * WHOLE as i16 + 1;

impl Len {
    /// Not said: from the contents or from the container.
    pub const AUTO: Len = Len(i16::MIN);
    /// Nothing.
    pub const ZERO: Len = Len(0);
    /// All of the container.
    pub const FULL: Len = fraction(1, 1);

    /// Logical pixels, at most 8191 either way.
    pub const fn px(v: i32) -> Len {
        let most = SHARES as i32 - 1;
        Len(if v > most { most } else if v < -most { -most } else { v } as i16)
    }

    /// In display pixels, from the length of the container. `None` when it is
    /// automatic, or a share of what is not known.
    pub(crate) fn get(self, env: &Env, of: Option<i32>) -> Option<i32> {
        match self.0 {
            i16::MIN => None,
            v if v < SHARES => Some(env.px(v.into())),
            // down, so that the shares never add up to more than the whole
            v if v < SIZES => of.map(|of| (i64::from(of) * i64::from(v - SHARES) / i64::from(WHOLE)) as i32),
            v => Size::ALL.get((v - SIZES) as usize).map(|s| env.size(*s)),
        }
    }

    /// Automatic in place of a share of the container.
    pub(crate) fn without_share(self) -> Len {
        if (SHARES..SIZES).contains(&self.0) { Len::AUTO } else { self }
    }

    pub(crate) fn is_auto(self) -> bool {
        self == Len::AUTO
    }
}

/// `n` parts of the container divided in `of`: `fraction(1, 3)`.
pub const fn fraction(n: i32, of: i32) -> Len {
    let v = if of <= 0 || n <= 0 { 0 } else { n as i64 * WHOLE as i64 / of as i64 };
    let most = 2 * WHOLE as i64;
    Len(SHARES + if v > most { most } else { v } as i16)
}

impl From<i32> for Len {
    fn from(v: i32) -> Len {
        Len::px(v)
    }
}

impl From<Size> for Len {
    fn from(size: Size) -> Len {
        Size::ALL.iter().position(|s| *s == size).map_or(Len::AUTO, |i| Len(SIZES + i as i16))
    }
}
