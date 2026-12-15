// SPDX-License-Identifier: MPL-2.0
//! Which theme paints the menu and the drop-down (destination: the facade / app layer): the one place with a theme
//! `if`. The components and the apps only hold a `Box<dyn PartPainter>`.
//!
//! - `Material`: `theme_material` with the tokens of the style in use;
//! - `Host`: the WinUI 3 theme (`theme_host::HostTheme::try_new`: the probe and the images) and, if the host cannot
//!   paint it, the classic one (`theme_classic`), from the host's system colours. `force_classic` skips WinUI (tests).
//!   `theme_host` and `theme_classic` do not know each other.
//!
//! A theme is built once here; the app builds another when the style or the light/dark mode changes (the images of
//! the host theme are made for one scheme).
use crate::app::Host;
use crate::lite_colors::Scheme;
use crate::theme::PartPainter;
use crate::theme_classic::ClassicTheme;
use crate::theme_host::{HostParams, HostTheme, SkinMeasures};
use crate::theme_material::MaterialTheme;
use crate::tokens::STYLES;
use alloc::boxed::Box;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeChoice {
    Material,
    Host {
        /// Skip the WinUI path (the 9x path of the tests, on any host).
        force_classic: bool,
    },
}

/// What a theme is built from: the style and the scheme in use, and the heights of the label and the small fonts (the
/// classic theme measures its rows from them).
#[derive(Clone, Copy)]
pub struct Measures {
    pub style: usize,
    pub dark: bool,
    pub scheme: Scheme,
    pub host_colors: [u32; 21],
    pub label_h: i32,
    pub small_h: i32,
}

pub fn resolve(choice: ThemeChoice, host: &mut dyn Host, m: &Measures) -> Box<dyn PartPainter> {
    match choice {
        ThemeChoice::Material => resolve_without_host(choice, m).unwrap_or_else(|| Box::new(MaterialTheme::new(m.style, m.scheme))),
        ThemeChoice::Host { force_classic } => {
            let k = &STYLES[m.style.min(2)];
            let params = HostParams {
                measures: SkinMeasures { cb: k.cb, btn: k.btn, field: k.field, chip: k.chip },
                style: m.style,
                dark: m.dark,
                sicon: k.sicon,
                page: m.scheme.surface,
                small: m.small_h,
            };
            if !force_classic && let Some(t) = HostTheme::try_new(host, &params) {
                return Box::new(t);
            }
            Box::new(ClassicTheme::new(m.host_colors, m.small_h, m.label_h))
        }
    }
}

/// The theme of `choice` when it can be made without asking the host (the Material one), for a repaint that finds the
/// theme made for another style or scheme.
pub fn resolve_without_host(choice: ThemeChoice, m: &Measures) -> Option<Box<dyn PartPainter>> {
    match choice {
        ThemeChoice::Material => Some(Box::new(MaterialTheme::new(m.style, m.scheme))),
        ThemeChoice::Host { .. } => None,
    }
}
