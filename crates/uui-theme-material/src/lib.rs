// SPDX-License-Identifier: MPL-2.0

//! Material 3 theme of universal-ui: reference, Lite and super-dense.
//!
//! [`Material::new`] takes the [`Flavour`] (which dimensions), the [`Seed`]
//! (which of the precomputed colour schemes) and light or dark. The theme
//! paints both the controls and, when chosen as the frame, the window frame.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod chrome;
mod common;
mod draw;
mod measures;
mod scheme;

pub use scheme::{SCHEMES, Scheme, Seed};

use measures::Measures;
use uui_scene::shape::{intersect, mix};
use uui_theme::{
    ButtonKind, CaptionAlign, CaptionButton, CaptionShape, CardKind, ColorRef, ColorRole, Common, Drawn, FieldLabel, Label, Metric, Part, Rect, Rgb, Size, State, Style, Target,
    TextRole, TextStyle, Theme, rgb,
};

/// Which dimensions of Material are used.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Flavour {
    /// The measures of the Material 3 tokens: full corners and shadows.
    Reference,
    /// Compact controls, outlines in place of shadows. Our default.
    #[default]
    Lite,
    /// Lite scaled by 0.75, the size of old desktop controls.
    Dense,
}

/// Public `COLOR_*` numbers the theme paints with.
pub(crate) mod index {
    pub const SCROLLBAR: usize = 0;
    pub const ACTIVECAPTION: usize = 2;
    pub const INACTIVECAPTION: usize = 3;
    pub const MENU: usize = 4;
    pub const CAPTIONTEXT: usize = 9;
    pub const ACTIVEBORDER: usize = 10;
    pub const INACTIVEBORDER: usize = 11;
    pub const HIGHLIGHT: usize = 13;
    pub const BTNFACE: usize = 15;
    pub const BTNSHADOW: usize = 16;
    pub const INACTIVECAPTIONTEXT: usize = 19;
    pub const BTNHIGHLIGHT: usize = 20;
    pub const DKSHADOW: usize = 21;
    pub const LIGHT3D: usize = 22;
    pub const MENUBAR: usize = 30;
    pub const COUNT: usize = 31;
}

/// The Material theme.
#[derive(Clone, Debug)]
pub struct Material {
    flavour: Flavour,
    seed: Seed,
    dark: bool,
    low_res: bool,
    pub(crate) m: &'static Measures,
    pub(crate) c: Scheme,
    colors: [ColorRef; index::COUNT],
}

/// `0x00RRGGBB` to `0x00BBGGRR` (the conversion is its own inverse).
const fn colorref(c: Rgb) -> ColorRef {
    rgb(c)
}

/// The default `COLOR_*` table of a scheme. `menu` is the surface of popups
/// (mockup: surface-container-low in the reference, surface in the others).
fn table(c: &Scheme, menu: Rgb) -> [ColorRef; index::COUNT] {
    [
        c.surface_high,            // SCROLLBAR
        c.surface_container,       // BACKGROUND
        c.surface_high,            // ACTIVECAPTION
        c.surface_low,             // INACTIVECAPTION
        menu,                      // MENU
        c.surface,                 // WINDOW
        c.outline,                 // WINDOWFRAME
        c.on_surface,              // MENUTEXT
        c.on_surface,              // WINDOWTEXT
        c.on_surface,              // CAPTIONTEXT
        c.surface_high,            // ACTIVEBORDER
        c.surface_low,             // INACTIVEBORDER
        c.surface_container,       // APPWORKSPACE
        c.secondary_container,     // HIGHLIGHT
        c.on_secondary_container,  // HIGHLIGHTTEXT
        c.surface_container,       // BTNFACE
        c.outline_variant,         // BTNSHADOW
        c.on_surface_variant,      // GRAYTEXT
        c.on_surface,              // BTNTEXT
        mix(c.on_surface_variant, c.surface_low, 60), // INACTIVECAPTIONTEXT
        c.surface,                 // BTNHIGHLIGHT
        c.outline,                 // 3DDKSHADOW
        c.surface_low,             // 3DLIGHT
        c.surface,                 // INFOTEXT (tooltips are inverted)
        c.on_surface,              // INFOBK
        0,
        c.primary,                 // HOTLIGHT
        c.surface_high,            // GRADIENTACTIVECAPTION
        c.surface_low,             // GRADIENTINACTIVECAPTION
        c.secondary_container,     // MENUHILIGHT
        c.surface_low,             // MENUBAR
    ]
    .map(colorref)
}

impl Material {
    /// A Material theme.
    pub fn new(flavour: Flavour, seed: Seed, dark: bool) -> Material {
        let m = match flavour {
            Flavour::Reference => &measures::REFERENCE,
            Flavour::Lite => &measures::LITE,
            Flavour::Dense => &measures::DENSE,
        };
        let c = SCHEMES[seed as usize][usize::from(dark)];
        let menu = if flavour == Flavour::Reference { c.surface_low } else { c.surface };
        Material { flavour, seed, dark, low_res: false, m, c, colors: table(&c, menu) }
    }

    /// Curves without intermediate colours: the cheap corners for weak
    /// hardware.
    pub fn low_resolution_corners(mut self, on: bool) -> Material {
        self.low_res = on;
        self
    }

    /// The flavour.
    pub fn flavour(&self) -> Flavour {
        self.flavour
    }

    /// The seed of the colour scheme.
    pub fn seed(&self) -> Seed {
        self.seed
    }

    /// The colour roles in use.
    pub fn scheme(&self) -> &Scheme {
        &self.c
    }

    /// Entry `i` of the consumer's table, or of ours when it is shorter.
    pub(crate) fn system(&self, colors: &[ColorRef], i: usize) -> Rgb {
        rgb(*colors.get(i).unwrap_or(&self.colors[i]))
    }
}

impl Theme for Material {
    fn draw(&self, t: &mut dyn Target, part: Part, r: Rect, state: State, colors: &[ColorRef]) -> Drawn {
        if r[2] <= r[0] || r[3] <= r[1] {
            return Drawn::Done;
        }
        // only the shadow of an elevated surface leaves the rectangle; the
        // clip also holds the handles and glyphs of rectangles too small
        let elevated = self.m.shadow
            && matches!(
                part,
                Part::MenuPopup
                    | Part::Common(
                        Common::Dialog
                            | Common::Snackbar
                            | Common::Tooltip
                            | Common::Fab
                            | Common::Card(CardKind::Elevated)
                            | Common::Button(ButtonKind::Elevated)
                    )
            );
        let old = t.clip();
        if !elevated {
            t.set_clip(intersect(old, r));
        }
        let clip = t.clip();
        if clip[2] > clip[0] && clip[3] > clip[1] {
            match part {
                Part::Common(part) => self.common(t, part, r, state, colors),
                _ => self.chrome(t, part, r, state, colors),
            }
        }
        t.set_clip(old);
        Drawn::Done
    }

    fn content(&self, part: Part, r: Rect, _: State) -> Rect {
        // nothing moves when pushed: Material shows it with a layer
        let inset = match part {
            Part::FieldFrame => 2,
            Part::MenuPopup => return [r[0], r[1] + self.m.menu_pad, r[2], r[3] - self.m.menu_pad],
            Part::WindowBorder { width, .. } => width,
            Part::GroupBox => self.m.pad,
            _ => 0,
        };
        [r[0] + inset, r[1] + inset, r[2] - inset, r[3] - inset]
    }

    fn label(&self, part: Part, state: State, colors: &[ColorRef]) -> Label {
        Label { color: colorref(self.ink(part, state, colors)), emboss: None }
    }

    fn preferred(&self, part: Part) -> Option<(i32, i32)> {
        let m = self.m;
        Some(match part {
            Part::CheckBox | Part::RadioButton => (m.cb, m.cb),
            Part::MenuCheck | Part::MenuArrow => (m.sicon, m.sicon),
            Part::DropButton => (m.btn, m.btn),
            Part::SizeGrip => (m.scroll, m.scroll),
            Part::CaptionButton(_) | Part::Common(Common::CaptionButton(..)) => (m.caption_button, m.caption),
            // no arrows on the scroll bars
            _ => return None,
        })
    }

    fn metric(&self, metric: Metric) -> Option<i32> {
        let m = self.m;
        Some(match metric {
            Metric::CaptionHeight => m.caption,
            Metric::CaptionButtonWidth => m.caption_button,
            Metric::SizingBorder => 4,
            Metric::FixedBorder => 1,
            Metric::MenuHeight => m.bar,
            Metric::ScrollWidth | Metric::ScrollHeight => m.scroll,
            Metric::FieldInset => 2,
            _ => return None,
        })
    }

    fn default_colors(&self) -> &[ColorRef] {
        &self.colors
    }
}

impl Style for Material {
    fn draws(&self, part: Common) -> bool {
        !matches!(part, Common::MenuTitle | Common::PopupList)
    }

    fn focus_on_label(&self) -> bool {
        false
    }

    fn name(&self) -> &'static str {
        match self.flavour {
            Flavour::Reference => "Material 3",
            Flavour::Lite => "Material Lite",
            Flavour::Dense => "Material Dense",
        }
    }

    fn dark(&self) -> bool {
        self.dark
    }

    fn text(&self, role: TextRole) -> TextStyle {
        let m = self.m;
        let (size, weight) = match role {
            TextRole::Body => (m.body, 400),
            TextRole::Strong => (m.body, 600),
            TextRole::Button => (m.ui, 600),
            TextRole::Small => (m.small, 400),
            TextRole::Title => (m.title, 600),
            TextRole::Headline => (m.title + m.gap / 2, 400),
            TextRole::Caption => (m.small, 400),
            TextRole::Menu => (m.ui + 1, 400),
        };
        let faces: &'static [&'static str] = match self.flavour {
            Flavour::Reference => &["Roboto", "Segoe UI"],
            _ => &["Segoe UI", "Roboto"],
        };
        TextStyle { faces, size, weight, line: size + 6, smooth: true }
    }

    fn size(&self, size: Size) -> i32 {
        let m = self.m;
        match size {
            Size::Button | Size::Segment => m.btn,
            Size::ButtonPad => m.bpad,
            Size::ButtonMin => m.button_min,
            Size::IconButton | Size::CalendarDay => m.btn,
            Size::Icon => m.icon,
            Size::Fab => m.fab,
            Size::Field => m.field,
            Size::FieldPad => if m.field >= 40 { 14 } else { 10 },
            Size::Check => m.cb,
            Size::SwitchWidth => m.sw[0],
            Size::SwitchHeight => m.sw[1],
            // wider than the bar it shows, so that the focus ring fits inside
            Size::SliderThumb => common::THUMB,
            Size::SliderThumbHeight => m.thumb_h,
            Size::SliderTrack => m.thumb_h,
            Size::Progress => m.progress,
            Size::Tab => m.tab,
            Size::TabPad => m.bpad * 3 / 4,
            Size::Chip => m.chip,
            Size::Row => m.list,
            Size::ColumnHeader => m.row,
            Size::MenuItem => m.menu_item,
            Size::MenuSeparator => 9,
            Size::MenuPad => m.menu_pad,
            Size::MenuLead => if self.flavour == Flavour::Reference { 24 + 12 } else { m.sicon + 12 },
            Size::MenuBar => m.bar,
            Size::ToolBar => m.btn + 16,
            Size::StatusBar => m.status,
            Size::SideItem => m.nav_open,
            Size::RailItem => m.rail_cell,
            Size::Rail => m.rail,
            Size::SideBar => m.rail_open,
            Size::NavigationBar => m.nav_bar,
            Size::ScrollBar => m.scroll,
            Size::CardPad => m.pad,
            Size::Gap => m.lgap,
            Size::Spacing => m.gap,
            _ => m.btn,
        }
    }

    fn color(&self, role: ColorRole) -> Rgb {
        let c = &self.c;
        match role {
            ColorRole::Window => c.surface_container,
            ColorRole::View => c.surface,
            ColorRole::Text => c.on_surface,
            ColorRole::TextDim | ColorRole::Placeholder => c.on_surface_variant,
            ColorRole::TextDisabled => self.disabled_ink(),
            ColorRole::Accent | ColorRole::Link => c.primary,
            ColorRole::OnAccent => c.on_primary,
            ColorRole::Line => c.outline_variant,
            ColorRole::Selection => c.secondary_container,
            ColorRole::OnSelection => c.on_secondary_container,
            ColorRole::Error => c.error,
            ColorRole::OnError => c.on_error,
            ColorRole::SideBar => c.surface_low,
            _ => c.on_surface,
        }
    }

    fn caption(&self) -> CaptionShape {
        let m = self.m;
        CaptionShape {
            height: m.caption,
            order: &[CaptionButton::Minimize, CaptionButton::Maximize, CaptionButton::Close],
            width: m.caption_button,
            close_width: m.caption_button,
            button_height: m.caption,
            // docs/scaffold.md A9 and §6: as tall as the row, up to 48
            align: CaptionAlign::Stretch { most: 48 },
            ..CaptionShape::BASE
        }
    }

    fn field_label(&self) -> FieldLabel {
        // a floating label does not fit in the dense field
        if self.flavour == Flavour::Dense { FieldLabel::Above } else { FieldLabel::Inside }
    }
}
