// SPDX-License-Identifier: MPL-2.0

//! Material 3 theme of universal-ui.
//!
//! [`Material::new`] takes the [`Seed`] (which of the precomputed palettes) and light or dark. It follows the page of Material as it is now. Two options change it, and
//! go together: [`Material::density`] takes height away, for a desktop, and [`Material::waves`] draws progress in waves. [`PRESETS`] gives names to the
//! four combinations an app offers. The theme paints both the controls and, when chosen as the frame, the window frame.
//!
//! Every measure and colour is a token with the name Material gives it (`md.sys.color.primary`,
//! `md.comp.button.small.container.height`), to be changed with [`Style::set_token`]; [`Style::own_tokens`] lists
//! them. A token of every theme (`uui.size.button`) changes the one of Material it stands for, and the name of
//! Material wins when both are given.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

extern crate alloc;

mod chrome;
mod common;
mod draw;
mod expressive;
mod motion;
mod ripple;
mod scheme;
mod tokens;
mod tools;

pub use scheme::Seed;

use alloc::vec::Vec;

use tokens::{ButtonSet, COUNT, IconButtonSet, JoinSet, Is, Kind, T, TABLE};
use uui_scene::shape::{inset, intersect, is_empty, mix};
use uui_theme::{
    ButtonMeasures, ButtonSize, ChipMeasures, RowMeasures, FabMeasures, FabMenuMeasures, FabSize, GroupMeasures, SplitMeasures, IconButtonMeasures, IconButtonWidth,
    ButtonKind, CaptionAlign, CaptionButton, CaptionShape, CardKind, Change, ColorRef, ColorRole, Common, Corner, Drawn, Effect, Fade, FieldKind, FieldLabel, Ink, InkStep, Label, Mark, MenuPart, MenuShape, Metric, Move, Moving, Part, Passage, Rect,
    Rgb, RibbonTabs, Scale, Size, State, Style, Target, TextRole, TextStyle, Theme, Token, ToolShape, Tuning, Value, rgb,
};

/// Public `COLOR_*` numbers the theme paints with.
pub(crate) mod index {
    pub const SCROLLBAR: usize = 0;
    pub const ACTIVECAPTION: usize = 2;
    pub const INACTIVECAPTION: usize = 3;
    pub const MENU: usize = 4;
    pub const CAPTIONTEXT: usize = 9;
    pub const ACTIVEBORDER: usize = 10;
    pub const INACTIVEBORDER: usize = 11;
    pub const BTNFACE: usize = 15;
    pub const BTNSHADOW: usize = 16;
    pub const INACTIVECAPTIONTEXT: usize = 19;
    pub const BTNHIGHLIGHT: usize = 20;
    pub const DKSHADOW: usize = 21;
    pub const LIGHT3D: usize = 22;
    pub const MENUBAR: usize = 30;
    pub const COUNT: usize = 31;
}

/// Height of our title bar and width of its buttons, in logical pixels.
const CAPTION: (i32, i32) = (40, 40);
/// Space above and below the entries of a baseline menu, as around its divider.
const BASELINE_PAD: i32 = 8;
/// Radius of the corners of the window.
pub(crate) const WINDOW_RADIUS: i32 = 12;

/// The Material theme.
#[derive(Clone, Debug)]
pub struct Material {
    /// Only its scale is used: the changes of the app are in `named` and `general`.
    tune: Tuning,
    seed: Seed,
    dark: bool,
    /// The steps of density and the smooth curves the theme was built with: what those tokens are at rest.
    steps: i32,
    smooth: bool,
    /// Progress goes in waves.
    waves: bool,
    /// What the app changed by the name of Material, by token: a change works out the whole table again, so finding
    /// one must not cost a search.
    named: [Option<i32>; COUNT],
    /// The same, by a name every theme has.
    general: [Option<i32>; COUNT],
    /// The value of each token, in logical pixels.
    values: [i32; COUNT],
    /// The same, in display pixels.
    pixels: [i32; COUNT],
    colors: [ColorRef; index::COUNT],
    spill: i32,
}

/// A combination of the options of [`Material`] with a name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Preset {
    /// Stable name.
    pub id: &'static str,
    /// Name shown.
    pub name: &'static str,
    /// See [`Material::density`].
    pub density: u8,
    /// See [`Material::waves`].
    pub waves: bool,
}

/// The combinations an app offers by name.
pub const PRESETS: [Preset; 4] = [
    Preset { id: "material", name: "Material 3", density: 0, waves: false },
    Preset { id: "material-dense", name: "Material 3, dense", density: 2, waves: false },
    Preset { id: "material-wavy", name: "Material 3, wavy progress", density: 0, waves: true },
    Preset { id: "material-wavy-dense", name: "Material 3, dense, wavy progress", density: 2, waves: true },
];

/// The parts that leave their rectangle by more than the focus ring.
const OUTSIDE: [Part; 9] = [
    Part::CheckBox, Part::RadioButton, Part::MenuPopup, Part::Common(Common::Dialog { foot: 0 }), Part::Common(Common::Snackbar), Part::Common(Common::Fab),
    Part::Common(Common::Card(CardKind::Elevated)), Part::Common(Common::Button(ButtonKind::Elevated)), Part::Common(Common::Switch { position: 0 }),
];

/// `0x00RRGGBB` to `0x00BBGGRR` (the conversion is its own inverse).
const fn colorref(c: Rgb) -> ColorRef {
    rgb(c)
}

/// Thousandths as an opacity in 1/255.
const fn opacity(thousandths: i32) -> u8 {
    let v = if thousandths > 1000 { 1000 } else { thousandths };
    ((v * 255 + 500) / 1000) as u8
}

impl Material {
    /// Material, with a palette, light or dark.
    pub fn new(seed: Seed, dark: bool) -> Material {
        let mut m = Material {
            tune: Tuning::NEW,
            seed,
            dark,
            steps: 0,
            smooth: true,
            waves: false,
            named: [None; COUNT],
            general: [None; COUNT],
            values: [0; COUNT],
            pixels: [0; COUNT],
            colors: [0; index::COUNT],
            spill: 0,
        };
        m.resolve();
        m
    }

    /// One of the [`PRESETS`], by its id.
    pub fn preset(id: &str, seed: Seed, dark: bool) -> Option<Material> {
        let p = PRESETS.iter().find(|p| p.id == id)?;
        Some(Material::new(seed, dark).density(p.density).waves(p.waves))
    }

    /// Progress bars and rings in waves, at any density. The page of Material gives both shapes, and the flat one as the default.
    pub fn waves(mut self, on: bool) -> Material {
        self.waves = on;
        self.resolve();
        self
    }

    /// Material dense: two steps of density, and the published `xsmall` button (32) in place of the `small` one (40).
    pub fn dense(seed: Seed, dark: bool) -> Material {
        Material::new(seed, dark).density(2)
    }

    /// 0 to 3 steps of density, of 4 pixels of height each. Text, icons, corners and side paddings stay as they are.
    /// Buttons take one of the published sizes instead: `small`, and `xsmall` from the second step on.
    /// The token `md.density` changes it, and goes back to this.
    pub fn density(mut self, steps: u8) -> Material {
        self.steps = i32::from(steps.min(3));
        self.resolve();
        self
    }

    /// Curves without intermediate colours: the cheap corners for weak
    /// hardware. The token `uui.effect.smooth` changes it, and goes back to this.
    pub fn low_resolution_corners(mut self, on: bool) -> Material {
        self.smooth = !on;
        self.resolve();
        self
    }

    /// The seed of the palette.
    pub fn seed(&self) -> Seed {
        self.seed
    }

    /// Works out every token. Painting only reads the results.
    fn resolve(&mut self) {
        let density = self.value(T::Density, 0);
        for (i, (_, t, _)) in TABLE.iter().enumerate() {
            let v = self.value(*t, density as usize);
            self.values[i] = v;
            self.pixels[i] = match tokens::kind(*t) {
                Kind::Px | Kind::Round => self.tune.scale.px(v),
                Kind::Line => self.tune.scale.stroke(v),
                Kind::Color | Kind::Num => v,
            };
        }
        self.colors = self.table();
        self.spill = OUTSIDE.iter().map(|part| self.outside(*part, true)).max().unwrap_or(0);
    }

    /// The value of a token: what the app gave it, by the name of Material before the one of every theme, or where
    /// the table points.
    fn value(&self, mut t: T, density: usize) -> i32 {
        loop {
            // the button in use has a common name only: the change of the published one it stands for goes first
            let is = self.is(t);
            let picked = match is {
                Is::Pick(small, xsmall) => Some(if density as i32 >= tokens::DENSE { xsmall } else { small }),
                _ => None,
            };
            if let Some(v) = picked.and_then(|p| self.named[p as usize]).or(self.named[t as usize]).or(self.general[t as usize]) {
                return v;
            }
            t = match is {
                Is::Built => return if t == T::Density { self.steps } else { i32::from(self.smooth) },
                Is::As(other) => other,
                Is::Pick(small, _) => picked.unwrap_or(small),
                Is::Tone(light, dark) => if self.dark { dark } else { light },
                Is::Ref => return scheme::PALETTES[self.seed as usize][t as usize] as i32,
                Is::Over(under, over, share) => {
                    let of = |t| self.value(t, density);
                    return mix(of(under) as Rgb, of(over) as Rgb, opacity(of(share))) as i32;
                }
                Is::Px(v) | Is::Round(v) | Is::Line(v) | Is::Num(v) => return v,
                Is::Steps(v) => return v[density],
            };
        }
    }

    /// Where a token takes its value from, before the app changes anything.
    fn is(&self, t: T) -> Is {
        expressive::wavy(t).filter(|_| self.waves).unwrap_or(TABLE[t as usize].2)
    }

    /// The colour of a token.
    pub(crate) fn rgb(&self, t: T) -> Rgb {
        self.values[t as usize] as Rgb
    }

    /// The measure of a token, in display pixels.
    pub(crate) fn px(&self, t: T) -> i32 {
        self.pixels[t as usize]
    }

    /// The same in 1/16 of a pixel, not rounded to whole ones.
    pub(crate) fn px16(&self, t: T) -> i32 {
        self.tune.scale.px16(self.values[t as usize])
    }

    /// The opacity of a token.
    pub(crate) fn alpha(&self, t: T) -> u8 {
        opacity(self.values[t as usize])
    }

    /// The number of a token.
    pub(crate) fn number(&self, t: T) -> i32 {
        self.values[t as usize]
    }

    /// A constant of the drawing, in display pixels.
    pub(crate) fn dp(&self, v: i32) -> i32 {
        self.tune.scale.px(v)
    }

    /// The first token a common one stands for.
    fn of(&self, token: Token) -> i32 {
        tokens::same(token).first().map_or(0, |t| self.number(*t))
    }

    /// The default `COLOR_*` table.
    fn table(&self) -> [ColorRef; index::COUNT] {
        let c = |t| self.rgb(t);
        [
            c(T::SysSurfaceContainerHigh),  // SCROLLBAR
            c(T::UWindow),                  // BACKGROUND
            c(T::SysSecondaryContainer),    // ACTIVECAPTION
            c(T::SysSurfaceContainerHigh),  // INACTIVECAPTION
            c(T::MenusFace),                // MENU
            c(T::UView),                    // WINDOW
            c(T::SysOutline),               // WINDOWFRAME
            c(T::MenuInk),                  // MENUTEXT
            c(T::SysOnSurface),             // WINDOWTEXT
            c(T::SysOnSecondaryContainer),  // CAPTIONTEXT
            c(T::SysSecondaryContainer),    // ACTIVEBORDER
            c(T::SysSurfaceContainerHigh),  // INACTIVEBORDER
            c(T::SysSurfaceContainer),      // APPWORKSPACE
            c(T::RowOnFace),                // HIGHLIGHT
            c(T::RowOnInk),                 // HIGHLIGHTTEXT
            c(T::UWindow),                  // BTNFACE
            c(T::DividerColor),             // BTNSHADOW
            c(T::SysOnSurfaceVariant),      // GRAYTEXT
            c(T::SysOnSurface),             // BTNTEXT
            mix(c(T::SysOnSurfaceVariant), c(T::SysSurfaceContainerHigh), 60), // INACTIVECAPTIONTEXT
            c(T::SysSurface),               // BTNHIGHLIGHT
            c(T::SysOutline),               // 3DDKSHADOW
            c(T::SysSurfaceContainerLow),   // 3DLIGHT
            c(T::TooltipInk),               // INFOTEXT
            c(T::TooltipFace),              // INFOBK
            0,
            c(T::TextInk),                  // HOTLIGHT
            c(T::SysSecondaryContainer),    // GRADIENTACTIVECAPTION
            c(T::SysSurfaceContainerHigh),  // GRADIENTINACTIVECAPTION
            c(T::MenusOnFace),              // MENUHILIGHT
            c(T::SysSurfaceContainerLow),   // MENUBAR
        ]
        .map(colorref)
    }

    /// Entry `i` of the consumer's table, or of ours when it is shorter.
    pub(crate) fn system(&self, colors: &[ColorRef], i: usize) -> Rgb {
        rgb(*colors.get(i).unwrap_or(&self.colors[i]))
    }

    /// How far, in logical pixels, the drawing of a part leaves its rectangle: its shadow in the state where it is
    /// highest, the circle around a mark and, with the focus, the ring.
    pub(crate) fn outside(&self, part: Part, focused: bool) -> i32 {
        let shadow = |level: T| if self.number(T::UShadow) == 0 { 0 } else { draw::reach(self.number(level)) };
        let circle = |layer: T, mark: T| (self.number(layer) - self.number(mark) + 1) / 2;
        let (out, ringed) = match part {
            Part::CheckBox => (circle(T::CheckLayer, T::CheckSize), true),
            Part::RadioButton => (circle(T::RadioLayer, T::RadioSize), true),
            // the default one is a filled one
            Part::PushButton => (shadow(T::FilledLevel).max(shadow(T::FilledHotLevel)), true),
            Part::MenuPopup | Part::Common(Common::PopupList | Common::BaselineMenu(MenuPart::Popup)) => (shadow(T::MenuLevel), false),
            Part::Common(part) => match part {
                Common::LooseBar { .. } | Common::Gallery { open: true } | Common::Ribbon { over: true } => (shadow(T::MenuLevel), false),
                Common::Tool { .. } | Common::ToolBox | Common::LooseClose | Common::GalleryTile => (0, true),
                Common::Dialog { .. } => (shadow(T::DialogLevel), false),
                Common::Snackbar => (shadow(T::SnackbarLevel), false),
                Common::Chip => (shadow(T::ChipLevel).max(shadow(T::ChipHotLevel)), true),
                Common::FormedChip(form) => (if form.elevated { shadow(T::ChipHighLevel).max(shadow(T::ChipHighHotLevel)) } else { shadow(T::ChipLevel).max(shadow(T::ChipHotLevel)) }, true),
                Common::FabMenuClose(_) | Common::FabMenuItem(_) => (shadow(T::FabMenuCloseLevel).max(shadow(T::FabMenuHotLevel)), true),
                Common::Fab | Common::FormedFab(..) => (shadow(T::FabLevel).max(shadow(T::FabHotLevel)), true),
                Common::Card(CardKind::Elevated) => (shadow(T::ElevatedCardLevel).max(shadow(T::ElevatedCardHotLevel)), true),
                Common::Button(kind) | Common::FormedButton(kind, _) | Common::JoinedButton { kind, .. } => (common::levels(kind).map_or(0, |(rest, hot)| shadow(rest).max(shadow(hot))), true),
                Common::Switch { .. } => (circle(T::SwitchLayer, T::SwitchHeight), true),
                Common::Segment(_) | Common::IconButton(_) | Common::FormedIconButton(..) | Common::SliderThumb | Common::Card(_) | Common::Breadcrumb => (0, true),
                Common::Field { kind: FieldKind::Search, .. } => (0, true),
                _ => (0, false),
            },
            _ => (0, false),
        };
        out.max(if ringed && focused { self.number(T::FocusOuter) + self.number(T::FocusThickness) } else { 0 })
    }

    fn paint(&self, t: &mut dyn Target, part: Part, r: Rect, m: &Moving<'_>, colors: &[ColorRef]) {
        if is_empty(r) {
            return;
        }
        let state = m.state();
        let old = t.clip();
        // it also holds the handles and glyphs of rectangles too small for them
        let clip = intersect(old, inset(r, -self.dp(self.outside(part, state.has(State::FOCUSED)))));
        if !is_empty(clip) {
            t.set_clip(clip);
            match part {
                Part::Common(part) if self.express(t, part, r) => {}
                Part::Common(part) => self.common(t, part, r, m, colors),
                _ => self.chrome(t, part, r, m, colors),
            }
            t.set_clip(old);
        }
    }
}

impl Theme for Material {
    fn draw(&self, t: &mut dyn Target, part: Part, r: Rect, state: State, colors: &[ColorRef]) -> Drawn {
        self.paint(t, part, r, &Moving { fade: Fade::rest(state), inks: &[] }, colors);
        Drawn::Done
    }

    fn content(&self, part: Part, r: Rect, _: State) -> Rect {
        // nothing moves when pushed: Material shows it with a layer
        let (x, y) = match part {
            Part::FieldFrame => (self.dp(2), self.dp(2)),
            Part::MenuPopup | Part::Common(Common::PopupList) => (self.px(T::UMenuPadX), self.px(T::UMenuPad)),
            Part::Common(Common::BaselineMenu(MenuPart::Popup)) => (0, self.dp(BASELINE_PAD)),
            Part::WindowBorder { width, .. } => (width, width),
            Part::Common(Common::ToolBox) => return [r[0] + self.dp(5), r[1], r[2] - self.dp(tools::BOX_ARROW), r[3]],
            Part::GroupBox => (self.px(T::UCardPad), self.px(T::UCardPad)),
            _ => (0, 0),
        };
        [r[0] + x, r[1] + y, r[2] - x, r[3] - y]
    }

    fn label(&self, part: Part, state: State, colors: &[ColorRef]) -> Label {
        Label { color: colorref(self.ink(part, state, colors)), emboss: None }
    }

    fn preferred(&self, part: Part) -> Option<(i32, i32)> {
        let square = |t| {
            let side = self.number(t);
            (side, side)
        };
        Some(match part {
            Part::CheckBox => square(T::CheckSize),
            Part::RadioButton => square(T::RadioSize),
            Part::MenuCheck => square(T::MenusIcon),
            Part::MenuArrow => square(T::MenusIcon),
            Part::DropButton => square(T::IconButtonHeight),
            Part::SizeGrip => square(T::UScrollBar),
            Part::CaptionButton(_) | Part::Common(Common::CaptionButton(..)) => (CAPTION.1, CAPTION.0),
            // no arrows on the scroll bars
            _ => return None,
        })
    }

    fn metric(&self, metric: Metric) -> Option<i32> {
        Some(match metric {
            Metric::CaptionHeight => CAPTION.0,
            Metric::CaptionButtonWidth => CAPTION.1,
            Metric::SizingBorder => CaptionShape::BASE.border,
            Metric::FixedBorder => 1,
            Metric::MenuHeight => self.number(T::UMenuBar),
            Metric::ScrollWidth | Metric::ScrollHeight => self.number(T::UScrollBar),
            Metric::FieldInset => 2,
            _ => return None,
        })
    }

    fn default_colors(&self) -> &[ColorRef] {
        &self.colors
    }
}

impl Style for Material {
    fn tuning(&self) -> &Tuning {
        &self.tune
    }

    fn tuning_mut(&mut self) -> &mut Tuning {
        &mut self.tune
    }

    fn set_scale(&mut self, scale: Scale) {
        self.tune.scale = scale;
        self.resolve();
    }

    fn set_token(&mut self, name: &str, value: Option<Value>) -> bool {
        if let Some(token) = Token::parse(name).filter(|t| t.is_motion()) {
            return self.tune.set(token, value);
        }
        let one;
        let (targets, general): (&[T], bool) = match (tokens::find(name), Token::parse(name)) {
            (Some(t), _) => {
                one = [t];
                (&one, false)
            }
            (None, Some(token)) if value.is_none_or(|v| token.accepts(v)) => (tokens::same(token), true),
            _ => return false,
        };
        if targets.is_empty() || value.is_some_and(|v| targets.iter().any(|t| tokens::read(*t, v).is_none())) {
            return false;
        }
        let set = if general { &mut self.general } else { &mut self.named };
        for t in targets {
            set[*t as usize] = value.and_then(|v| tokens::read(*t, v));
        }
        self.resolve();
        true
    }

    fn token(&self, name: &str) -> Option<Value> {
        if let Some(token) = Token::parse(name).filter(|t| t.is_motion()) {
            return Some(Value::Motion(self.tune.motion(token)));
        }
        let t = tokens::find(name).or_else(|| tokens::same(Token::parse(name)?).first().copied())?;
        Some(tokens::show(t, self.number(t)))
    }

    fn own_tokens(&self) -> Vec<&'static str> {
        TABLE.iter().map(|t| t.0).filter(|name| name.starts_with("md.")).collect()
    }

    fn own_corner(&self, corner: Corner) -> i32 {
        self.of(Token::Corner(corner))
    }

    fn own_size(&self, size: Size) -> Option<i32> {
        Some(self.of(Token::Size(size)))
    }

    fn button(&self, size: Option<ButtonSize>) -> ButtonMeasures {
        let [height, pad, icon, gap] = ButtonSet::of(size).sizes.map(|t| self.number(t));
        let text = match size {
            None | Some(ButtonSize::XSmall | ButtonSize::Small) => TextRole::Button,
            Some(ButtonSize::Medium) => TextRole::ButtonMedium,
            Some(ButtonSize::Large) => TextRole::ButtonLarge,
            Some(ButtonSize::XLarge) => TextRole::ButtonXLarge,
        };
        ButtonMeasures { height, pad, icon, gap, text }
    }

    fn row(&self) -> RowMeasures {
        let n = |t| self.number(t);
        // a dense row is lower than a picture
        RowMeasures { icon: n(T::RowIcon), picture: n(T::RowPicture).min(n(T::RowHeight) - 4), gap: n(T::RowGap), apart: Some(n(T::RowApart)), line: Some(n(T::RowLinePad)) }
    }

    fn chip(&self) -> ChipMeasures {
        let n = |t| self.number(t);
        // a dense chip is lower than its picture and the space around it
        let height = n(T::ChipHeight);
        ChipMeasures {
            height, pad: n(T::ChipPad), pad_input: n(T::ChipPadInput), pad_icon: n(T::ChipPadIcon), pad_picture: n(T::ChipPadPicture), gap: n(T::ChipGap), icon: n(T::ChipIcon),
            picture: n(T::ChipPicture).min(height - 4),
        }
    }

    fn fab_menu(&self) -> Option<FabMenuMeasures> {
        let n = |t| self.number(t);
        Some(FabMenuMeasures {
            close: n(T::FabMenuCloseSize), close_icon: n(T::FabMenuCloseIcon), space: n(T::FabMenuSpace), item: n(T::FabMenuItemHeight), gap: n(T::FabMenuItemGap),
            pad: n(T::FabMenuItemPad), icon: n(T::FabMenuItemIcon), icon_gap: n(T::FabMenuItemIconGap), text: TextRole::ButtonMedium,
        })
    }

    fn group(&self, size: Option<ButtonSize>) -> GroupMeasures {
        let set = JoinSet::of(self.size_of(size));
        GroupMeasures { gap: self.number(set.gap), grow: self.number(set.grow) }
    }

    fn split(&self, size: Option<ButtonSize>) -> SplitMeasures {
        let set = JoinSet::of(self.size_of(size));
        let [start, end, gap, pad, mark] = set.measures.map(|t| self.number(t));
        SplitMeasures { lead: [start, end], gap, pad, mark, off: set.off }
    }

    fn fab(&self, size: FabSize) -> FabMeasures {
        let (all, text) = match size {
            FabSize::Regular => ([T::FabSize, T::IconSize, T::FabPad, T::FabGap], TextRole::ButtonMedium),
            FabSize::Medium => ([T::FabMediumSize, T::FabMediumIcon, T::FabMediumPad, T::FabMediumGap], TextRole::FabMedium),
            FabSize::Large => ([T::FabLargeSize, T::FabLargeIcon, T::FabLargePad, T::FabLargeGap], TextRole::ButtonLarge),
        };
        let [side, icon, pad, gap] = all.map(|t| self.number(t));
        FabMeasures { side, icon, pad, gap, text }
    }

    fn icon_button(&self, size: Option<ButtonSize>, width: IconButtonWidth) -> IconButtonMeasures {
        let set = IconButtonSet::of(size);
        let [height, icon, pad] = [set.height, set.icon, set.pads[width as usize]].map(|t| self.number(t));
        let width = if size.is_none() && width == IconButtonWidth::Default { self.number(T::UIconButtonWidth) } else { icon + 2 * pad };
        IconButtonMeasures { height, width, icon }
    }

    fn own_color(&self, role: ColorRole) -> Rgb {
        self.of(Token::Color(role)) as Rgb
    }

    fn own_effect(&self, effect: Effect) -> i32 {
        self.of(Token::Effect(effect))
    }

    fn own_text(&self, role: TextRole) -> TextStyle {
        TextStyle {
            faces: &["Roboto", "Segoe UI"],
            size: self.of(Token::TextSize(role)).clamp(1, 512),
            weight: self.of(Token::TextWeight(role)).clamp(1, 1000) as u16,
            line: self.of(Token::TextLine(role)).clamp(1, 512),
            smooth: true,
        }
    }

    fn takes_ink(&self, part: Part, state: State) -> bool {
        if self.number(T::URipple) == 0 || state.has(State::DISABLED) {
            return false;
        }
        match part {
            Part::PushButton | Part::MenuItem | Part::DropButton => true,
            Part::Common(part) => match part {
                // most cards only hold other things
                Common::Card(_) => state.has(State::PUSHED) || state.has(State::FOCUSED),
                Common::Button(_) | Common::FormedButton(..) | Common::IconButton(_) | Common::FormedIconButton(..) | Common::Fab | Common::FormedFab(..) | Common::FabMenuClose(_) | Common::FabMenuItem(_) | Common::JoinedButton { .. } | Common::Segment(_) | Common::Chip | Common::FormedChip(_) | Common::Tab(_) | Common::ListRow | Common::FormedRow(_) | Common::GridRow => true,
                Common::SideItem | Common::RailItem | Common::NavigationItem | Common::ColumnHeader(_) | Common::CalendarDay | Common::ExpanderHeader => true,
                Common::Tool { .. } | Common::LooseClose => true,
                Common::BaselineMenu(MenuPart::Item) | Common::TreeToggle | Common::TaskPaneHeader | Common::NavButton | Common::BreadcrumbSegment => true,
                _ => false,
            },
            _ => false,
        }
    }

    fn ink_step(&self, _: Part, r: Rect, ink: &Ink) -> InkStep {
        self.step(r, ink)
    }

    fn draw_ink(&self, t: &mut dyn Target, part: Part, r: Rect, state: State, inks: &[Ink]) {
        self.paint(t, part, r, &Moving { fade: Fade::rest(state), inks }, &self.colors);
    }

    fn draw_moving(&self, t: &mut dyn Target, part: Part, r: Rect, moving: &Moving<'_>) {
        self.paint(t, part, r, moving, &self.colors);
    }

    fn label_moving(&self, part: Part, fade: &Fade, colors: &[ColorRef]) -> Label {
        Label { color: colorref(self.ink_of(part, fade, colors)), emboss: None }
    }

    fn moves(&self, change: Change) -> Option<Move> {
        self.motion(change)
    }

    fn passage(&self, part: Part, on: bool) -> Passage {
        self.layer_passage(part, on)
    }

    fn slides(&self, mark: Mark) -> bool {
        // the others of Material do not travel: each pill grows in its place
        mark == Mark::Tab
    }

    fn draws(&self, part: Common) -> bool {
        (self.waves || !matches!(part, Common::ProgressWave { .. } | Common::ProgressRingWave { .. })) && !matches!(part, Common::MenuTitle | Common::SpinButton { .. } | Common::Select { .. } | Common::Combo { .. } | Common::ListFrame | Common::GridHeader(_) | Common::Mark(Mark::Segment | Mark::Side | Mark::Rail | Mark::Navigation | Mark::RibbonTab))
    }

    fn tools(&self) -> ToolShape {
        ToolShape {
            tabs: RibbonTabs::Alone,
            turn: motion::LATERAL_TURN,
            bar_pad: [6, 3, 6, 3],
            dock_pad: [8, 2, 8, 6],
            bar_gap: 8,
            separator: [7, 26],
            panel_margin: [8, 4, 8, 8],
            loose_pad: [7, 3, 7, 7],
            loose_ends: 8,
            locked_fills: false,
            ..ToolShape::BASE
        }
    }

    fn spill(&self) -> i32 {
        self.spill
    }

    fn reach(&self, part: Part) -> i32 {
        self.outside(part, true)
    }

    fn focus_on_label(&self) -> bool {
        false
    }

    fn name(&self) -> &'static str {
        match (self.waves, self.number(T::Density) != 0) {
            (false, false) => "Material",
            (false, true) => "Material dense",
            (true, false) => "Material wavy",
            (true, true) => "Material wavy dense",
        }
    }

    fn baseline_menu(&self) -> Option<MenuShape> {
        Some(MenuShape { item: self.number(T::MenuItemHeight), pad: BASELINE_PAD, side: 0, corner: self.number(T::MenuShape) })
    }

    fn waves(&self) -> Option<(u16, u16)> {
        self.waves.then_some(expressive::WAVES)
    }

    fn dark(&self) -> bool {
        self.dark
    }

    fn pane_line(&self) -> i32 {
        0
    }

    fn caption(&self) -> CaptionShape {
        CaptionShape {
            height: CAPTION.0,
            order: &[CaptionButton::Minimize, CaptionButton::Maximize, CaptionButton::Close],
            width: CAPTION.1,
            close_width: CAPTION.1,
            button_height: CAPTION.0,
            // round, as icon buttons: in the middle of a taller row
            align: CaptionAlign::Centre,
            margin: 8,
            unified_margin: 8,
            title_margin: 8,
            radius: WINDOW_RADIUS,
            bottom_radius: WINDOW_RADIUS,
            border: 1,
            ..CaptionShape::BASE
        }
    }

    fn field_label(&self) -> FieldLabel {
        // from the second step on a floating label does not fit in the field
        if self.number(T::Density) >= tokens::DENSE { FieldLabel::Above } else { FieldLabel::Inside }
    }
}
