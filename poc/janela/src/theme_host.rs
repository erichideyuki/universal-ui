// SPDX-License-Identifier: MPL-2.0
//! The host theme (destination: `uui-theme-host`): the controls painted by the host's own toolkit. On Windows 11 with a
//! WinUI 3 runtime that is WinUI 3, painted off-screen through `Host::native` and copied as images (`docs/temas.md`
//! section 6.1); the text, the focus and the place of everything stay ours.
//!
//! This file holds the `Skin` (the batch of images of a style and scheme: it moved here from `lite.rs`, and the mail demo
//! still uses it for its controls) and `HostTheme`, the `PartPainter` of the menu and the drop-down built on it. The
//! XAML elements and visual states of the menu parts come from the public WinUI 3 sources (the `microsoft-ui-xaml`
//! repository, MIT; recorded in `fontes-publicas.md`), checked by the probe (`configurator.exe /probe`):
//!
//! - the popup surface: a `Border` with the border brush and the corner radius the `MenuFlyoutPresenter` style uses
//!   (`SurfaceStrokeColorFlyoutBrush`, `OverlayCornerRadius`) and an opaque background (`SolidBackgroundFillColorQuarternaryBrush`),
//!   because the presenter alone paints nothing off-screen (its background is the acrylic brush);
//! - the item: `MenuFlyoutItem`, visual states `Normal`, `PointerOver`, `Pressed`;
//! - the check: `ToggleMenuFlyoutItem` with `IsChecked`; the separator: `MenuFlyoutSeparator`;
//! - the drop-down: `ComboBox` (already used by the mail demo), plus its `-` (disabled) state.
//!
//! Files of `microsoft-ui-xaml` (MIT) opened, with the paths of `fontes-publicas.md`: `dxaml/xcp/dxaml/themes/generic.xaml`,
//! `controls/dev/CommonStyles/MenuFlyout_themeresources.xaml`, `controls/dev/CommonStyles/CornerRadius_themeresources.xaml`,
//! `controls/dev/CommonStyles/Common_themeresources_any.xaml` and `controls/dev/CommonStyles/FlyoutPresenter_themeresources.xaml`.
//!
//! `try_new` answers `None` if the host cannot paint any of them; the choice between this theme and the classic one is
//! `theme_choice::resolve`. This theme does not know the classic one.
use crate::app::Host;
use crate::canvas::{Canvas, Image, Rect, over_colorref};
use crate::lite_icons::Ic;
use crate::paint;
use crate::theme::{Drawn, Label, Metric, Part, PartPainter, Role, State};
use alloc::string::String;
use alloc::vec::Vec;

fn number(n: u32) -> String {
    let mut s = String::new();
    crate::rt::number(&mut s, n);
    s
}

/// The measures of a style that the batch of images needs (the app passes them: this file reads no style table).
pub struct SkinMeasures {
    pub cb: i32,
    pub btn: i32,
    pub field: i32,
    pub chip: i32,
}

/// What `HostTheme::try_new` needs besides the measures of the images, computed by the caller (`theme_choice`).
pub struct HostParams {
    pub measures: SkinMeasures,
    /// The style index and the mode the images are made for (kept in the `Skin`).
    pub style: usize,
    pub dark: bool,
    /// The size of the arrow icon of a borderless drop-down.
    pub sicon: i32,
    /// What the text of a field sits on (the page of the app), as a COLORREF.
    pub page: u32,
    /// The height of the small font (the caption row).
    pub small: i32,
}

/// Os controles desenhados pelo sistema, para o modo host (`docs\temas.md` §6.1): no Windows 11, o WinUI 3. Cada
/// grupo é um controle em vários estados; o texto, o foco e o lugar de cada coisa continuam nossos.
pub(crate) struct Skin {
    /// Para que estilo e esquema as imagens foram feitas.
    pub(crate) key: (usize, bool),
    pub(crate) g: Vec<Vec<Image>>,
    /// As cores de texto do tema do sistema, pré-multiplicadas (ver `TEXT`).
    pub(crate) text: [u32; 5],
}

// os grupos
pub(crate) const G_BTN: usize = 0;
pub(crate) const G_ACC: usize = 1;
pub(crate) const G_TXT: usize = 2;
pub(crate) const G_CB: usize = 3; // + 1 marcado
pub(crate) const G_RB: usize = 5;
pub(crate) const G_TS: usize = 7;
pub(crate) const G_TB: usize = 9;
pub(crate) const G_CMB: usize = 10;
pub(crate) const G_TG: usize = 11;
pub(crate) const G_SL: usize = 13; // + 1 no máximo
pub(crate) const G_THUMB: usize = 15;
// the menu groups (only in a batch built with `menu`)
/// A closed drop-down at the height of a button: normal, pointer over, pressed.
pub(crate) const G_SEL: usize = 16;
pub(crate) const G_SEL_DIS: usize = 17;
pub(crate) const G_POP: usize = 18;
/// A menu item: normal, pointer over, pressed.
pub(crate) const G_ITEM: usize = 19;
pub(crate) const G_ITEM_CHK: usize = 20;
pub(crate) const G_SEP: usize = 21;

// as cores de texto
pub(crate) const T1: usize = 0;
pub(crate) const T2: usize = 1;
pub(crate) const TDIS: usize = 2;
pub(crate) const TACC: usize = 3;
pub(crate) const TACC_DIS: usize = 4;
const TEXT: [&str; 5] = [
    "TextFillColorPrimaryBrush",
    "TextFillColorSecondaryBrush",
    "TextFillColorDisabledBrush",
    "TextOnAccentFillColorPrimaryBrush",
    "TextOnAccentFillColorDisabledBrush",
];

/// Pede ao host os controles no tamanho do estilo e no esquema. Os de caixa (checkbox, radio, switch, slider) saem
/// na escala do nosso checkbox e são recortados ao que tem desenho; os de largura variável saem na nossa altura e
/// são esticados pelo miolo na hora de desenhar.
pub(crate) fn build_skin(host: &mut dyn Host, k: &SkinMeasures, dark: bool, key: (usize, bool), menu: bool) -> Option<Skin> {
    let glyph = (k.cb * 1000 / 16) as u32;
    let size = |w: i32, h: i32| {
        let mut s = String::from(" Width='");
        s.push_str(&number(w as u32));
        s.push_str("' Height='");
        s.push_str(&number(h as u32));
        s.push_str("' MinWidth='0' MinHeight='0'");
        s
    };
    let (btn, field, chip) = (size(k.btn * 4, k.btn), size(k.field * 4, k.field), size(k.chip * 4, k.chip));
    // (XAML sem a tag de fechar, estados com "-" para desativado, se é de caixa)
    let base: [(String, &[&str], bool); 15] = [
        (["<Button Padding='0'", &btn].concat(), &["", "PointerOver", "Pressed", "-"], false),
        (["<Button Padding='0' Style='{StaticResource AccentButtonStyle}'", &btn].concat(), &["", "PointerOver", "Pressed", "-"], false),
        (["<Button Padding='0' Background='Transparent' BorderBrush='Transparent'", &btn].concat(), &["", "PointerOver", "Pressed", "-"], false),
        ("<CheckBox MinWidth='0' Width='40' Padding='0'".into(), &["", "UncheckedPointerOver", "UncheckedPressed", "-"], true),
        ("<CheckBox MinWidth='0' Width='40' Padding='0' IsChecked='True'".into(), &["", "CheckedPointerOver", "CheckedPressed", "-"], true),
        ("<RadioButton MinWidth='0' Width='40' Padding='0'".into(), &["", "PointerOver", "Pressed"], true),
        ("<RadioButton MinWidth='0' Width='40' Padding='0' IsChecked='True'".into(), &["", "PointerOver", "Pressed"], true),
        ("<ToggleSwitch MinWidth='0' Width='64' OnContent='' OffContent=''".into(), &["", "PointerOver", "Pressed"], true),
        ("<ToggleSwitch MinWidth='0' Width='64' OnContent='' OffContent='' IsOn='True'".into(), &["", "PointerOver", "Pressed"], true),
        (["<TextBox", &field].concat(), &["", "PointerOver", "Focused"], false),
        (["<ComboBox", &field].concat(), &["", "PointerOver", "Pressed"], false),
        (["<ToggleButton Padding='0'", &chip].concat(), &["", "PointerOver", "Pressed"], false),
        (["<ToggleButton Padding='0' IsChecked='True'", &chip].concat(), &["", "CheckedPointerOver", "CheckedPressed"], false),
        ("<Slider Width='200' Maximum='100' Value='0'".into(), &["", "PointerOver", "Pressed"], true),
        ("<Slider Width='200' Maximum='100' Value='100'".into(), &[""], true),
    ];
    let mut groups: Vec<(usize, String, &[&str], bool)> = base.into_iter().enumerate().map(|(i, (tag, states, boxed))| (i, tag, states, boxed)).collect();
    if menu {
        let sel = size(k.btn * 4, k.btn);
        groups.push((G_SEL, ["<ComboBox", &sel].concat(), &["", "PointerOver", "Pressed"], false));
        groups.push((G_SEL_DIS, ["<ComboBox", &sel].concat(), &["-"], false));
        groups.push((
            G_POP,
            "<Border Width='48' Height='48' Background='{ThemeResource SolidBackgroundFillColorQuarternaryBrush}' BorderBrush='{ThemeResource SurfaceStrokeColorFlyoutBrush}' BorderThickness='1' CornerRadius='{ThemeResource OverlayCornerRadius}'".into(),
            &[""],
            false,
        ));
        groups.push((G_ITEM, "<MenuFlyoutItem Text='' Width='136'".into(), &["", "PointerOver", "Pressed"], false));
        groups.push((G_ITEM_CHK, "<ToggleMenuFlyoutItem Text='' Width='136' IsChecked='True'".into(), &[""], false));
        groups.push((G_SEP, "<MenuFlyoutSeparator Width='136'".into(), &[""], false));
    }
    let mut xaml = String::from(concat!(
        "<Canvas xmlns='http://schemas.microsoft.com/winfx/2006/xaml/presentation' ",
        "xmlns:x='http://schemas.microsoft.com/winfx/2006/xaml' Width='1560' Height='1100' RequestedTheme='"
    ));
    xaml.push_str(if dark { "Dark'>" } else { "Light'>" });
    let mut names: Vec<String> = Vec::new();
    let mut parts: Vec<(usize, &str, u32)> = Vec::new();
    let place = |xaml: &mut String, n: usize| {
        xaml.push_str(" Canvas.Left='");
        xaml.push_str(&number((n % 6) as u32 * 250 + 8));
        xaml.push_str("' Canvas.Top='");
        xaml.push_str(&number((n / 6) as u32 * 72 + 8));
        xaml.push('\'');
    };
    for (gi, tag, states, boxed) in groups.iter().map(|(s, t, st, b)| (*s, t, st, b)) {
        for state in states.iter() {
            let n = names.len();
            let mut name = String::from("p");
            name.push_str(&number(n as u32));
            xaml.push_str(tag);
            xaml.push_str(" x:Name='");
            xaml.push_str(&name);
            xaml.push('\'');
            place(&mut xaml, n);
            if *state == "-" {
                xaml.push_str(" IsEnabled='False'");
            }
            xaml.push_str("/>");
            names.push(name);
            parts.push((gi, if *state == "-" { "" } else { state }, if *boxed { glyph } else { 1000 }));
        }
    }
    for brush in TEXT {
        let n = names.len();
        let mut name = String::from("p");
        name.push_str(&number(n as u32));
        xaml.push_str("<Rectangle Width='4' Height='4' x:Name='");
        xaml.push_str(&name);
        xaml.push_str("' Fill='{ThemeResource ");
        xaml.push_str(brush);
        xaml.push_str("}'");
        place(&mut xaml, n);
        xaml.push_str("/>");
        names.push(name);
        parts.push((usize::MAX, "", 1000));
    }
    xaml.push_str("</Canvas>");
    let request: Vec<(&str, &str, u32)> = names.iter().zip(&parts).map(|(n, p)| (n.as_str(), p.1, p.2)).collect();
    let images = host.native(&xaml, &request)?;
    if images.len() != parts.len() {
        return None;
    }
    let mut g: Vec<Vec<Image>> = (0..=if menu { G_SEP } else { G_THUMB }).map(|_| Vec::new()).collect();
    let mut text = [0u32; 5];
    let mut ti = 0;
    for (img, p) in images.into_iter().zip(&parts) {
        if p.0 == usize::MAX {
            text[ti] = img.px.get((img.w * (img.h / 2) + img.w / 2) as usize).copied().unwrap_or(0);
            ti += 1;
        } else {
            g[p.0].push(img);
        }
    }
    // os de caixa: recortados ao que tem desenho, com o mesmo retângulo em todos os estados do controle
    for (gi, _, _, boxed) in groups.iter().map(|(s, t, st, b)| (*s, t, st, b)) {
        if !boxed {
            continue;
        }
        let mut u = [i32::MAX, i32::MAX, 0, 0];
        for img in &g[gi] {
            let b = img.bounds();
            u = [u[0].min(b[0]), u[1].min(b[1]), u[2].max(b[2]), u[3].max(b[3])];
        }
        for img in &mut g[gi] {
            *img = img.crop(u);
        }
    }
    // a alça do slider: o começo da imagem com o valor no mínimo, um quadrado da altura dela
    g[G_THUMB] = g[G_SL].iter().map(|img| img.crop([0, 0, img.h, img.h])).collect();
    Some(Skin { key, g, text })
}

impl Skin {
    /// A cor de texto `i` do sistema por cima de `under`.
    pub(crate) fn color(&self, i: usize, under: u32) -> u32 {
        over_colorref(self.text[i], under)
    }
}

impl Skin {
    /// O que fica embaixo do texto: o meio da imagem por cima de `under`.
    pub(crate) fn under(img: &Image, under: u32) -> u32 {
        over_colorref(img.px.get((img.w * (img.h / 2) + img.w / 2) as usize).copied().unwrap_or(0), under)
    }
}

// ------------------------------------------------------------------------------------------------ the menu theme

/// The host theme of the menu and the drop-down: WinUI 3 images, cut as nine-slices, and the text colours of the
/// system theme. The measures come from the sizes of the images the host returned (the item is as high as WinUI's).
pub struct HostTheme {
    skin: Skin,
    /// The popup surface (opaque) as a COLORREF, the line of the separator over it, and the check of an item.
    surface: u32,
    line: u32,
    check: Image,
    /// What the text of a field sits on (the page of the app).
    page: u32,
    sicon: i32,
    small: i32,
}

/// The inset of an item in the popup: the margin of the item (4) and the border of the surface (1); the vertical room
/// around the pill is its margin (2): the numbers of `MenuFlyoutItemMargin` and `MenuFlyoutPresenterThemePadding`
/// in `MenuFlyout_themeresources.xaml` of `microsoft-ui-xaml`.
const ITEM_MARGIN_V: i32 = 2;
const ITEM_INSET: i32 = 5;
/// The left padding of the text of an item (`MenuFlyoutItemThemePadding`, 11) and the room of the check
/// (`MenuFlyoutItemPlaceholderThemeThickness`, 28).
const TEXT_INSET: i32 = 11;
const CHECK_COLUMN: i32 = 28;
/// The corner the popup's nine-slice keeps as it is: our choice this round (the surface is a 48 px square whose corner is
/// `OverlayCornerRadius` = 8, `CornerRadius_themeresources.xaml`, plus the 1 px border; 12 leaves a margin).
const POP_CAP: i32 = 12;
/// The corners of the item's nine-slice: our choice this round (`ControlCornerRadius` = 4 in `CornerRadius_themeresources.xaml`,
/// and 6 leaves a margin).
const ITEM_CAP: i32 = 6;

impl HostTheme {
    /// Asks the host for the menu parts of `k` in `scheme`'s mode. `None` if it cannot paint them all.
    pub fn try_new(host: &mut dyn Host, p: &HostParams) -> Option<HostTheme> {
        let skin = build_skin(host, &p.measures, p.dark, (p.style, p.dark), true)?;
        let ok = |g: usize, n: usize| skin.g.get(g).is_some_and(|v| v.len() == n && v.iter().all(|i| i.w > 0 && i.h > 0));
        if !(ok(G_SEL, 3) && ok(G_SEL_DIS, 1) && ok(G_POP, 1) && ok(G_ITEM, 3) && ok(G_ITEM_CHK, 1) && ok(G_SEP, 1)) {
            return None;
        }
        let px = |i: &Image, x: i32, y: i32| i.px.get((i.w * y + x) as usize).copied().unwrap_or(0);
        let pop = &skin.g[G_POP][0];
        let surface = over_colorref(px(pop, pop.w / 2, pop.h / 2), 0xFFFFFF);
        let sep = &skin.g[G_SEP][0];
        let line = over_colorref(px(sep, sep.w / 2, sep.h / 2), surface);
        let chk = &skin.g[G_ITEM_CHK][0];
        let check = chk.crop([0, 0, (TEXT_INSET + CHECK_COLUMN).min(chk.w), chk.h]);
        Some(HostTheme { skin, surface, line, check, page: p.page, sicon: p.sicon, small: p.small })
    }

    fn item_h(&self) -> i32 {
        self.skin.g[G_ITEM][0].h
    }

    fn text(&self, t: usize, under: u32) -> u32 {
        self.skin.color(t, under)
    }
}

impl PartPainter for HostTheme {
    fn draw(&self, cv: &mut Canvas, part: Part, r: Rect, st: State, _under: Option<u32>) -> Drawn {
        let sk = &self.skin;
        match part {
            Part::MenuPopup => cv.image9(&sk.g[G_POP][0], r, [POP_CAP; 4]),
            Part::MenuItem => {
                let i = if st.has(State::PUSHED) { 2 } else if st.has(State::HOT) || st.has(State::SELECTED) { 1 } else { 0 };
                if i > 0 && !st.has(State::DISABLED) {
                    cv.image9(&sk.g[G_ITEM][i], [r[0], r[1] + ITEM_MARGIN_V, r[2], r[3] - ITEM_MARGIN_V], [ITEM_CAP; 4]);
                }
            }
            Part::MenuSeparator => paint::fill(cv, r[0], (r[1] + r[3]) / 2, r[2] - r[0], 1, self.line),
            Part::MenuCheck => {
                // the check of the toggle item sits at the left of its image: align the image with the item's edge
                let y = r[1] + ((r[3] - r[1]) - self.check.h) / 2;
                cv.image(&self.check, r[0] - TEXT_INSET, y);
            }
            Part::FieldFrame => {
                let (g, i) = if st.has(State::DISABLED) { (G_SEL_DIS, 0) } else if st.has(State::FOCUSED) || st.has(State::PUSHED) { (G_SEL, 2) } else if st.has(State::HOT) { (G_SEL, 1) } else { (G_SEL, 0) };
                let img = &sk.g[g][i];
                // the drop-down brings its arrow: 6 px of left corner and 40 of right cap, as the mail demo cuts it
                cv.image3(img, r[0], r[1] + ((r[3] - r[1]) - img.h) / 2, r[2] - r[0], [6, 40]);
            }
            Part::DropButton => {
                // only the borderless drop-down needs the arrow; the frame of the field has its own
                if st.has(State::BORDERLESS) {
                    let color = self.label(Part::DropButton, st).color;
                    paint::icon(cv, Ic::Chevron, r[0], r[1], r[2] - r[0], r[3] - r[1], color, self.sicon);
                }
            }
        }
        Drawn::Done
    }

    fn label(&self, part: Part, st: State) -> Label {
        let off = st.has(State::DISABLED);
        let color = match part {
            Part::DropButton => self.text(if off { TDIS } else { T2 }, self.page),
            Part::FieldFrame => self.text(if off { TDIS } else { T1 }, self.page),
            _ => self.text(if off { TDIS } else { T1 }, self.surface),
        };
        Label { color, emboss: None }
    }

    fn text_color(&self, role: Role, st: State) -> u32 {
        match role {
            Role::Secondary | Role::Caption => self.text(if st.has(State::DISABLED) { TDIS } else { T2 }, self.surface),
            Role::Surface => self.surface,
        }
    }

    fn metric(&self, metric: Metric, _extent: i32) -> Option<i32> {
        Some(match metric {
            Metric::MenuItemHeight => self.item_h() + 2 * ITEM_MARGIN_V,
            Metric::MenuItemInset => ITEM_INSET,
            Metric::MenuTextInset => TEXT_INSET,
            Metric::MenuPadding => 1 + ITEM_MARGIN_V,
            // the separator line with room above and below (our choice this round)
            Metric::MenuSeparatorHeight => 9,
            Metric::MenuCaptionHeight => self.small + 8,
            Metric::MenuCheckColumn => CHECK_COLUMN,
            // our choice this round (no number in the sources opened)
            Metric::MenuSecondaryGap => 12,
            // no number of the source for these: the app's own minimum and the natural width rule
            Metric::MenuMinWidth | Metric::MenuMaxWidth => return None,
            Metric::PopupOverhang => 0,
            // the 11 and the 40 are what the mail demo already used for the ComboBox (`lite.rs`: text at x + 11, caps [6, 40]); the
            // 11 is also the left padding of `MenuFlyoutItemThemePadding`, the 40 is our choice (the room of the baked arrow)
            Metric::FieldTextInset => 11,
            Metric::FieldTrail => 40,
            Metric::FieldArrowWidth => self.sicon,
            Metric::FieldArrowInset => 0,
        })
    }

    fn name(&self) -> &'static str {
        "winui"
    }
}
