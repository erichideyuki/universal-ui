// SPDX-License-Identifier: MPL-2.0

//! The parts of the common components, and the ink of every label.

use uui_scene::shape::{Corners, blend, blend_round, blend_stroke, centred, disc16, intersect, line16, mix, ring16, sweep16};
use uui_scene::{fit, mid};
use uui_theme::{
    ButtonForm, ButtonKind, CardKind, ChipForm, RowForm, Place, FabKind, FabSize, Joint, ColorRef, Common, Fade, FieldKind, IconButtonKind, Mark, MenuPart, Moving, Part, Rect, Rgb, ScrollPart, State, Style, Target, TextRole, ONE, busy_ring, part_of,
};

use crate::draw::{Glyph, contrast, light};
use crate::ripple::Layer;
use crate::tokens::{ButtonSet, IconButtonSet, T};
use crate::{WINDOW_RADIUS, Material, index};

/// Chosen: a toggle or a selected item.
pub(crate) fn chosen(s: State) -> bool {
    s.has(State::SELECTED) || s.has(State::CHECKED)
}

/// Colours of a button: container, if any, content, and the opacity of the container when disabled, if it has one then. The tokens
/// tell the last one: also a button with no container at rest has it, and an icon button only when it has one while enabled.
type Look = (Option<T>, T, Option<T>);

pub(crate) fn button_look(kind: ButtonKind, toggle: bool, on: bool) -> Look {
    let (face, ink, off) = match (kind, on) {
        (ButtonKind::Filled, false) if toggle => (Some(T::FilledRestFace), T::FilledRestInk, T::FilledOff),
        (ButtonKind::Filled, false) => (Some(T::FilledFace), T::FilledInk, T::FilledOff),
        (ButtonKind::Filled, true) => (Some(T::FilledOnFace), T::FilledOnInk, T::FilledOff),
        (ButtonKind::Tonal, false) => (Some(T::TonalFace), T::TonalInk, T::TonalOff),
        (ButtonKind::Tonal, true) => (Some(T::TonalOnFace), T::TonalOnInk, T::TonalOff),
        (ButtonKind::Elevated, false) => (Some(T::ElevatedFace), T::ElevatedInk, T::ElevatedOff),
        (ButtonKind::Elevated, true) => (Some(T::ElevatedOnFace), T::ElevatedOnInk, T::ElevatedOff),
        (ButtonKind::Outlined | ButtonKind::Standard, false) => (None, T::OutlinedInk, T::OutlinedOff),
        (ButtonKind::Outlined | ButtonKind::Standard, true) => (Some(T::OutlinedOnFace), T::OutlinedOnInk, T::OutlinedOff),
        (ButtonKind::Text, false) => (None, T::TextInk, T::TextOff),
        // Material has no chosen text button: it is a tonal one
        (ButtonKind::Text, true) => (Some(T::TonalFace), T::TonalInk, T::TextOff),
    };
    (face, ink, Some(off))
}

fn icon_look(kind: IconButtonKind, toggle: bool, on: bool) -> Look {
    match (kind, on) {
        (IconButtonKind::Standard, false) => (None, T::IconInk, None),
        (IconButtonKind::Standard, true) => (None, T::IconOnInk, None),
        (IconButtonKind::Filled, false) if toggle => (Some(T::IconFilledRestFace), T::IconFilledRestInk, Some(T::IconFilledOff)),
        (IconButtonKind::Filled, false) => (Some(T::IconFilledFace), T::IconFilledInk, Some(T::IconFilledOff)),
        (IconButtonKind::Filled, true) => (Some(T::IconFilledOnFace), T::IconFilledOnInk, Some(T::IconFilledOff)),
        (IconButtonKind::Tonal, false) => (Some(T::IconTonalFace), T::IconTonalInk, Some(T::IconTonalOff)),
        (IconButtonKind::Tonal, true) => (Some(T::IconTonalOnFace), T::IconTonalOnInk, Some(T::IconTonalOff)),
        (IconButtonKind::Outlined, false) => (None, T::IconOutlinedInk, None),
        (IconButtonKind::Outlined, true) => (Some(T::IconOutlinedOnFace), T::IconOutlinedOnInk, Some(T::IconOutlinedOff)),
    }
}

/// The colours of a part that is a button.
fn look_of(part: Part, s: State) -> Option<Look> {
    let on = chosen(s);
    Some(match part {
        Part::PushButton => button_look(if s.has(State::DEFAULT) { ButtonKind::Filled } else { ButtonKind::Outlined }, false, on),
        Part::Common(Common::Button(kind)) => button_look(kind, false, on),
        Part::Common(Common::FormedButton(kind, form)) => button_look(kind, form.toggle, on),
        Part::Common(Common::JoinedButton { kind, joint, .. }) => button_look(kind, joint == Joint::Group, on && joint == Joint::Group),
        Part::Common(Common::IconButton(kind)) => icon_look(kind, false, on),
        Part::Common(Common::FormedIconButton(kind, form)) => icon_look(kind, form.toggle, on),
        _ => return None,
    })
}

/// Container and content of a floating action button.
pub(crate) const fn fab_look(kind: FabKind) -> (T, T) {
    match kind {
        FabKind::PrimaryContainer => (T::FabFace, T::FabInk),
        FabKind::SecondaryContainer => (T::FabSecondaryFace, T::FabSecondaryInk),
        FabKind::TertiaryContainer => (T::FabTertiaryFace, T::FabTertiaryInk),
        FabKind::Primary => (T::FabPrimaryFullFace, T::FabPrimaryFullInk),
        FabKind::Secondary => (T::FabSecondaryFullFace, T::FabSecondaryFullInk),
        FabKind::Tertiary => (T::FabTertiaryFullFace, T::FabTertiaryFullInk),
    }
}

/// The same of what it opens: the button that closes, and an action.
const fn fab_menu_look(kind: FabKind, close: bool) -> (T, T) {
    match (kind, close) {
        (FabKind::Primary | FabKind::PrimaryContainer, true) => (T::FabMenuPrimaryClose, T::FabMenuPrimaryCloseInk),
        (FabKind::Primary | FabKind::PrimaryContainer, false) => (T::FabMenuPrimaryItem, T::FabMenuPrimaryItemInk),
        (FabKind::Secondary | FabKind::SecondaryContainer, true) => (T::FabMenuSecondaryClose, T::FabMenuSecondaryCloseInk),
        (FabKind::Secondary | FabKind::SecondaryContainer, false) => (T::FabMenuSecondaryItem, T::FabMenuSecondaryItemInk),
        (FabKind::Tertiary | FabKind::TertiaryContainer, true) => (T::FabMenuTertiaryClose, T::FabMenuTertiaryCloseInk),
        (FabKind::Tertiary | FabKind::TertiaryContainer, false) => (T::FabMenuTertiaryItem, T::FabMenuTertiaryItemInk),
    }
}

/// How high a button is at rest and under the pointer, for those that rise.
pub(crate) const fn levels(kind: ButtonKind) -> Option<(T, T)> {
    match kind {
        ButtonKind::Filled => Some((T::FilledLevel, T::FilledHotLevel)),
        ButtonKind::Tonal => Some((T::TonalLevel, T::TonalHotLevel)),
        ButtonKind::Elevated => Some((T::ElevatedLevel, T::ElevatedHotLevel)),
        ButtonKind::Outlined | ButtonKind::Standard | ButtonKind::Text => None,
    }
}

/// Any of the bits that say that something is chosen.
const CHOSEN: State = State::SELECTED.with(State::CHECKED);

/// How much of something there is, as an opacity: all of it in the states where `there` says so.
pub(crate) fn there(fade: &Fade, there: impl Fn(State) -> bool) -> u8 {
    fade.number(|s| if there(s) { 255 } else { 0 }).clamp(0, 255) as u8
}

/// The colour of a label while its container changes: straight from one to the other, but where the container goes from light to dark and the label
/// from dark to light. There the two would be the same on the way, so the label changes at once, at the moment when the other colour reads better.
pub(crate) fn readable(fade: &Fade, ink: impl Fn(State) -> Rgb, face: impl Fn(State) -> Rgb) -> Rgb {
    let s = fade.state();
    for bit in [State::SELECTED, State::CHECKED] {
        if fade.of(bit) == if s.has(bit) { ONE } else { 0 } {
            continue;
        }
        let ends = [s.without(bit), s.with(bit)];
        let (inks, faces) = (ends.map(&ink), ends.map(&face));
        let darker = [0, 1].map(|i| light(inks[i]) < light(faces[i]));
        if darker[0] != darker[1] && inks[0] != inks[1] {
            let now = fade.mix(&face);
            return if contrast(inks[0], now) >= contrast(inks[1], now) { inks[0] } else { inks[1] };
        }
    }
    fade.mix(ink)
}

/// The container that a part has when it is chosen.
struct Item {
    shape: Corners,
    on_face: T,
}

impl Material {
    /// Colour of the label or icon on a part, as `0x00RRGGBB`. It follows
    /// what `draw` paints for the same state.
    pub(crate) fn ink(&self, part: Part, s: State, colors: &[ColorRef]) -> Rgb {
        let on = chosen(s);
        let pick = |rest: T, selected: T| if on { selected } else { rest };
        if let Some((_, ink, off)) = look_of(part, s) {
            return if s.has(State::DISABLED) { self.dim_on(off) } else { self.rgb(ink) };
        }
        let token = match part {
            Part::CaptionButton(_) | Part::Common(Common::CaptionButton(..)) => return self.dim(self.caption_ink(s, colors), s),
            Part::Caption | Part::Common(Common::WindowBack { .. }) => return self.caption_ink(s, colors),
            Part::MenuItem | Part::MenuCheck | Part::MenuArrow => if s.has(State::CHECKED) && part == Part::MenuItem || s.has(State::OPEN) { T::MenusOnInk } else { T::MenuInk },
            Part::DropButton | Part::Scroll { part: ScrollPart::ArrowStart | ScrollPart::ArrowEnd, .. } => T::SysOnSurfaceVariant,
            Part::Common(common) => match common {
                Common::BaselineMenu(MenuPart::Check | MenuPart::Arrow) => T::SysOnSurfaceVariant,
                Common::BaselineMenu(_) => if on || s.has(State::OPEN) { T::MenuOnInk } else { T::MenuInk },
                Common::Fab => T::FabInk,
                Common::FormedFab(kind, _) => fab_look(kind).1,
                Common::FabMenuClose(kind) => fab_menu_look(kind, true).1,
                Common::FabMenuItem(kind) => fab_menu_look(kind, false).1,
                Common::Segment(_) => pick(T::FilledRestInk, T::FilledOnInk),
                Common::ListRow | Common::FormedRow(_) | Common::GridRow if s.has(State::DISABLED) => return self.row_off(on).1,
                Common::ListRow | Common::FormedRow(_) | Common::GridRow | Common::Card(_) => pick(T::RowInk, T::RowOnInk),
                Common::Chip | Common::FormedChip(_) => pick(T::ChipInk, T::ChipOnInk),
                Common::Avatar => T::AvatarInk,
                Common::SideItem | Common::RailItem => pick(T::RailInk, T::RailOnInk),
                Common::NavigationItem => pick(T::NavInk, T::NavOnInk),
                Common::Tab(_) => pick(T::TabInk, T::TabOnInk),
                Common::CalendarDay => pick(if s.has(State::DEFAULT) { T::TodayInk } else { T::DayInk }, T::DayOnInk),
                Common::Tool { .. } => pick(T::SysOnSurface, T::SysOnSecondaryContainer),
                Common::Ribbon { .. } | Common::LooseBar { .. } | Common::LooseClose => T::SysOnSurfaceVariant,
                // on a light page, and halfway to it when it cannot be chosen
                Common::GalleryTile => return if s.has(State::DISABLED) { 0x8D_8D8D } else { 0x1B_1B1B },
                Common::Badge => T::BadgeInk,
                Common::Tooltip => T::TooltipInk,
                Common::Snackbar => T::SnackbarInk,
                Common::ColumnHeader(_) | Common::StatusBar | Common::TreeToggle | Common::NavButton => T::SysOnSurfaceVariant,
                Common::BreadcrumbSegment => pick(T::SysOnSurfaceVariant, T::RowOnInk),
                _ => T::SysOnSurface,
            },
            _ => T::SysOnSurface,
        };
        self.dim(self.rgb(token), s)
    }

    /// The same while the state changes.
    pub(crate) fn ink_of(&self, part: Part, fade: &Fade, colors: &[ColorRef]) -> Rgb {
        readable(fade, |s| self.ink(part, s, colors), |s| self.rgb(self.under(part, s)))
    }

    /// What is under the label of a part that may have a container of the opposite lightness when it is chosen.
    fn under(&self, part: Part, s: State) -> T {
        let on = chosen(s);
        let face = match part {
            _ if let Some(look) = look_of(part, s) => look.0,
            Part::Common(Common::Segment(_)) => Some(if on { T::FilledOnFace } else { T::FilledRestFace }),
            Part::Common(Common::Chip | Common::FormedChip(_)) => on.then_some(T::ChipOnFace),
            Part::Common(Common::CalendarDay) => on.then_some(T::DayOnFace),
            _ => None,
        };
        face.unwrap_or(T::SysSurface)
    }

    /// The container that a part has in some states: its colour and how much of it there is.
    pub(crate) fn cover(&self, fade: &Fade, face: impl Fn(State) -> Option<T>) -> Option<(Rgb, u8)> {
        let alpha = there(fade, |s| face(s).is_some());
        // where there is none, it is the one that comes or goes
        let color = |s: State| face(s).or_else(|| face(s.with(CHOSEN))).map_or(0, |f| self.rgb(f));
        (alpha > 0).then(|| (fade.mix(color), alpha))
    }

    /// A corner radius that is not the same in every state.
    pub(crate) fn radius(&self, r: Rect, m: &Moving<'_>, shape: impl Fn(State) -> T) -> i32 {
        if m.fade.is_rest() {
            return self.px(shape(m.state()));
        }
        // between two that can be seen, and not up to "as round as possible"
        let most = (r[2] - r[0]).min(r[3] - r[1]) / 2;
        m.fade.measure(|s| self.px(shape(s)).min(most)).max(0)
    }

    /// The container of a button with the layer of its state.
    pub(crate) fn container(&self, t: &mut dyn Target, r: Rect, shape: Corners, look: impl Fn(State) -> Look, m: &Moving<'_>) {
        self.container_as(t, r, shape, look, m, Layer::ALL);
    }

    /// The same, with a layer that sees another state.
    pub(crate) fn container_as(&self, t: &mut dyn Target, r: Rect, shape: Corners, look: impl Fn(State) -> Look, m: &Moving<'_>, sees: fn(State) -> State) {
        let (_, _, off) = look(m.state());
        if let Some(off) = off && m.state().has(State::DISABLED) {
            return self.veil(t, r, shape, off);
        }
        let ink = readable(&m.fade, |s| self.rgb(look(s).1), |s| self.rgb(look(s).0.unwrap_or(T::SysSurface)));
        self.layer(t, Layer { r, shape, face: self.cover(&m.fade, |s| look(s).0), ink, sees }, m);
    }

    /// The corner of a button. The page of Material says that a press *can* change it; here only that of a toggle button does (Eric, 2026-12-26).
    fn shape_of(&self, s: State, form: ButtonForm, pressed: T, rest: T) -> T {
        if form.toggle { self.pressed_or(s, pressed, rest) } else { rest }
    }

    /// The ink of what is disabled: its opacity over that of its container, over the surface.
    fn dim_on(&self, off: Option<T>) -> Rgb {
        let (surface, ink, flat) = (self.rgb(T::SysSurface), self.rgb(T::SysOnSurface), self.rgb(T::UTextDisabled));
        match off {
            // an app that gives the colour itself gets it
            Some(off) if flat == mix(surface, ink, self.alpha(T::Disabled)) => mix(mix(surface, ink, self.alpha(off)), ink, self.alpha(T::Disabled)),
            _ => flat,
        }
    }

    pub(crate) fn button(&self, t: &mut dyn Target, (kind, form): (ButtonKind, ButtonForm), r: Rect, m: &Moving<'_>) {
        let s = m.state();
        let off = s.has(State::DISABLED);
        let set = ButtonSet::of(form.size);
        let radius = self.radius(r, m, |s| self.shape_of(s, form, set.pressed, set.shape(form.square, chosen(s))));
        let shape = Corners::all(radius);
        let level = levels(kind).filter(|_| !off).map(|(rest, hot)| self.lifted(rest, hot, m));
        if let Some(level) = level {
            self.elevate(t, r, radius, level);
        }
        self.container(t, r, shape, |s| button_look(kind, form.toggle, chosen(s)), m);
        if kind == ButtonKind::Elevated && let Some(level) = level {
            self.edge_of(t, r, radius, level);
        }
        if matches!(kind, ButtonKind::Outlined | ButtonKind::Standard) {
            // the default button of a dialog, when it is not a filled one
            let default = s.has(State::DEFAULT) && !off;
            let (width, color) = if default { (2 * self.px(set.line), T::SysPrimary) } else { (self.px(set.line), T::OutlinedLine) };
            self.fading_line(t, r, shape, width, self.rgb(color), there(&m.fade, |s| !chosen(s)));
        }
        self.focus(t, r, shape, m, false);
    }

    /// A border that is there in some states only.
    pub(crate) fn fading_line(&self, t: &mut dyn Target, r: Rect, shape: Corners, width: i32, color: Rgb, alpha: u8) {
        if alpha > 0 {
            blend_stroke(t, r, shape, width, color, alpha, self.smoothing());
        }
    }

    /// The baseline menu: square highlights from edge to edge, and one grey more for what is chosen.
    fn baseline_menu(&self, t: &mut dyn Target, menu: MenuPart, r: Rect, m: &Moving<'_>) {
        let ink = || self.ink_of(Part::Common(Common::BaselineMenu(menu)), &m.fade, &[]);
        match menu {
            MenuPart::Popup => self.surface(t, r, self.px(T::MenuShape), self.rgb(T::MenuFace), T::MenuLevel),
            MenuPart::Item => {
                let face = self.cover(&m.fade, |s| (!s.has(State::DISABLED) && (s.has(State::CHECKED) || s.has(State::OPEN))).then_some(T::MenuOnFace));
                self.layer(t, Layer { r, shape: Corners::all(0), face, ink: ink(), sees: |s| s.when(s.has(State::SELECTED), State::HOT) }, m);
                self.focus(t, r, Corners::all(0), m, true);
            }
            MenuPart::Separator => self.line(t, r, T::MenuLine, T::MenuLineColor),
            MenuPart::Check => self.glyph(t, Glyph::Check, r, self.px(T::MenuMark), ink()),
            MenuPart::Arrow => self.glyph(t, Glyph::Right, r, self.px(T::MenuArrow), ink()),
        }
    }

    fn icon_button(&self, t: &mut dyn Target, (kind, form): (IconButtonKind, ButtonForm), r: Rect, m: &Moving<'_>) {
        let set = IconButtonSet::of(form.size);
        let shape = Corners::all(self.radius(r, m, |s| self.shape_of(s, form, set.pressed, set.shape(form.square, chosen(s)))));
        self.container(t, r, shape, |s| icon_look(kind, form.toggle, chosen(s)), m);
        if kind == IconButtonKind::Outlined {
            self.fading_line(t, r, shape, self.px(set.line), self.rgb(T::IconOutlinedLine), there(&m.fade, |s| !chosen(s)));
        }
        self.focus(t, r, shape, m, false);
    }

    /// The circle that shows the state around a mark smaller than the pointer's target.
    fn halo(&self, t: &mut dyn Target, r: Rect, size: T, ink: Rgb, m: &Moving<'_>) {
        // the parity of the mark, for one centre
        let grow = |from: i32, to: i32| self.px(size) + ((self.px(size) ^ (to - from)) & 1);
        let around = centred(r, grow(r[0], r[2]), grow(r[1], r[3]));
        // the focus has its ring
        self.layer(t, Layer { r: around, shape: Corners::FULL, face: None, ink, sees: |s| s.without(State::FOCUSED) }, &Moving { fade: m.fade, inks: &[] });
    }

    pub(crate) fn check_box(&self, t: &mut dyn Target, r: Rect, m: &Moving<'_>) {
        let (s, fade) = (m.state(), &m.fade);
        let off = s.has(State::DISABLED);
        let on = |s: State| s.has(State::CHECKED) || s.has(State::MIXED);
        let side = (r[2] - r[0]).min(r[3] - r[1]);
        let b = centred(r, side, side);
        let shape = Corners::all(self.px(T::CheckShape));
        let active = |s: State| s.has(State::HOT) || s.has(State::PUSHED) || s.has(State::FOCUSED);
        // how much of the mark is drawn, and how much of that is a dash; from one mark to the other the box stays full
        let (check, dash) = (fade.shape(State::CHECKED), fade.shape(State::MIXED));
        let full = if on(s) && check > 0 && dash > 0 { 255 } else { there(fade, on) };
        let error = |s: State| s.has(State::ERROR);
        let face = fade.mix(|s| self.rgb(if error(s) { T::CheckErrorFace } else { T::CheckOnFace }));
        let halo = fade.mix(|s| self.rgb(match (on(s), error(s)) {
            (true, true) => T::CheckErrorFace,
            (true, false) => T::CheckOnFace,
            (false, true) => T::CheckErrorLine,
            (false, false) => T::SysOnSurface,
        }));
        self.halo(t, b, T::CheckLayer, halo, m);
        if full < 255 {
            let line = fade.mix(|s| self.rgb(if error(s) { T::CheckErrorLine } else if active(s) { T::CheckHotLine } else { T::CheckLineColor }));
            self.stroke(t, b, shape, self.px(T::CheckLine), self.dim(line, s));
        }
        self.faded(t, b, full, |t| {
            self.fill(t, b, shape, self.dim(face, s));
            let ink = if off { self.rgb(T::CheckOffInk) } else { fade.mix(|s| self.rgb(if error(s) { T::CheckErrorInk } else { T::CheckOnInk })) };
            let done = if s.has(State::MIXED) { dash == ONE } else { check == ONE && dash == 0 };
            if on(s) && done {
                self.glyph(t, if s.has(State::MIXED) { Glyph::Dash } else { Glyph::Check }, b, side, ink);
            } else {
                // it is drawn as it comes, and only fades as it goes
                let drawn = if on(s) { check.max(0) + dash.max(0) } else { ONE };
                let dash = ((i64::from(dash.max(0)) << 16) / i64::from((check.max(0) + dash.max(0)).max(1))) as i32;
                self.mark(t, b, side, ink, dash, drawn);
            }
        });
        self.focus(t, b, shape, m, false);
    }

    pub(crate) fn radio(&self, t: &mut dyn Target, r: Rect, m: &Moving<'_>) {
        let s = m.state();
        let active = |s: State| s.has(State::HOT) || s.has(State::PUSHED) || s.has(State::FOCUSED);
        let ink = m.fade.mix(|s| self.rgb(if s.has(State::CHECKED) { T::RadioOnInk } else if active(s) { T::RadioHotInk } else { T::RadioInk }));
        self.halo(t, r, T::RadioLayer, ink, m);
        // ring and dot around one exact centre: 20 wide, a line of 2, a dot of 10
        let (cx, cy) = Material::middle(r);
        let d = (r[2] - r[0]).min(r[3] - r[1]) * 16;
        let (line, color) = (self.tune.scale.stroke(2) * 16, self.dim(ink, s));
        ring16(t, cx, cy, (d - line) / 2, line, color, self.smoothing());
        let dot = part_of(d / 4, m.fade.shape(State::CHECKED));
        if dot > 0 {
            disc16(t, cx, cy, dot, color, self.smoothing());
        }
        self.focus(t, r, Corners::FULL, m, false);
    }

    fn switch(&self, t: &mut dyn Target, position: u16, r: Rect, m: &Moving<'_>) {
        let s = m.state();
        let off = s.has(State::DISABLED);
        let (w, h) = (r[2] - r[0], r[3] - r[1]);
        let pos = i32::from(position.min(1000));
        // the colours go with the handle
        let on = ((pos * 255 + 500) / 1000) as u8;
        let active = |s: State| s.has(State::HOT) || s.has(State::PUSHED) || s.has(State::FOCUSED);
        let shape = Corners::all(self.px(T::SwitchShape));
        let faded = mix(self.rgb(T::SysSurface), self.rgb(T::SysOnSurface), self.alpha(T::SwitchOffTrack));
        let full = if off { faded } else { self.rgb(T::SwitchOnTrack) };
        if on == 255 {
            self.fill(t, r, shape, full);
        } else {
            let face = self.rgb(T::SwitchTrack);
            let face = if off { mix(self.rgb(T::SysSurface), face, self.alpha(T::SwitchOffTrack)) } else { face };
            self.fill(t, r, shape, mix(face, full, on));
            self.stroke(t, r, shape, self.px(T::SwitchLine), mix(if off { faded } else { self.rgb(T::SwitchLineColor) }, full, on));
        }
        // the handle grows as it travels, around a centre in 1/16 of a pixel
        let (small, big) = (self.px16(T::SwitchSize), self.px16(T::SwitchOnSize));
        let size = small + (big - small) * pos / 1000;
        // and it is larger still under a press
        let size = m.fade.measure(|s| if s.has(State::PUSHED) && !off { self.px16(T::SwitchPressed) } else { size }).clamp(16, h * 16);
        let (cx, cy) = (r[0] * 16 + h * 8 + (w - h) * 16 * pos / 1000, (r[1] + r[3]) * 8);
        if !off {
            // the circle of the state goes around the handle; its place in whole pixels is enough
            let (x, y) = ((cx + 8) >> 4, h & 1);
            let square = [x - 1, mid(r[1], r[3], 2 + y), x + 1, mid(r[1], r[3], 2 + y) + 2 + y];
            self.halo(t, square, T::SwitchLayer, mix(self.rgb(T::SysOnSurface), self.rgb(T::SwitchOnTrack), on), m);
        }
        let (from, to) = if off {
            (self.rgb(T::UTextDisabled), self.rgb(T::SysSurface))
        } else {
            (
                m.fade.mix(|s| self.rgb(if active(s) { T::SwitchHotHandle } else { T::SwitchHandle })),
                m.fade.mix(|s| self.rgb(if active(s) { T::SwitchOnHotHandle } else { T::SwitchOnHandle })),
            )
        };
        disc16(t, cx, cy, size / 2, mix(from, to, on), self.smoothing());
        self.focus(t, r, shape, m, false);
    }

    /// The handle of a slider, thinner under a press and with the focus.
    fn thumb(&self, t: &mut dyn Target, r: Rect, m: &Moving<'_>) {
        let held = |s: State| (s.has(State::PUSHED) || s.has(State::FOCUSED)) && !s.has(State::DISABLED);
        let most = (r[2] - r[0]) * 16;
        let width = m.fade.measure(|s| if held(s) { self.px16(T::SliderPressed).min(most) } else { most }).clamp(16, most);
        let (x, half) = (Material::middle(r).0, width / 2);
        line16(t, (x, r[1] * 16 + half), (x, r[3] * 16 - half), width, self.dim(self.rgb(T::SliderHandle), m.state()), self.smoothing());
        self.focus(t, r, Corners::FULL, m, false);
    }

    /// The colour of a quiet part of a control, or what is left of it when disabled.
    fn rest(&self, color: T, share: T, s: State) -> Rgb {
        if s.has(State::DISABLED) { mix(self.rgb(T::SysSurface), self.rgb(T::SysOnSurface), self.alpha(share)) } else { self.rgb(color) }
    }

    fn slider_track(&self, t: &mut dyn Target, value: u16, r: Rect, s: State) {
        let thumb = self.px(T::SliderHandleWidth);
        // where the component puts the handle: it travels inside the track
        let at = r[0] + ((r[2] - r[0] - thumb) * i32::from(value.min(1000)) + 500) / 1000;
        let bar = centred(r, r[2] - r[0], fit(r[3] - r[1], self.px16(T::SliderTrack)));
        // a new value changes only what is beside the handle, the gap and the inner corner: it is all the slider repaints
        let gap = self.px(T::SliderGap);
        let near = self.px(T::SliderInner).min(self.dp(self.number(T::SliderGap) + self.number(T::SliderInner)) - gap);
        let far = (bar[3] - bar[1]) / 2;
        let old = t.clip();
        let done = [bar[0], bar[1], at - gap, bar[3]];
        if done[2] > done[0] {
            // a piece too short for its round end is a longer one, cut
            let whole = [done[0], done[1], done[2].max(bar[0] + 2 * far), done[3]];
            t.set_clip(intersect(old, done));
            self.fill(t, whole, Corners { tl: far, bl: far, tr: near, br: near }, self.dim(self.rgb(T::SliderDone), s));
        }
        let todo = [at + thumb + gap, bar[1], bar[2], bar[3]];
        if todo[2] > todo[0] {
            let whole = [todo[0].min(bar[2] - 2 * far), todo[1], todo[2], todo[3]];
            t.set_clip(intersect(old, todo));
            self.fill(t, whole, Corners { tl: near, bl: near, tr: far, br: far }, self.rest(T::SliderRest, T::SliderOffRest, s));
            // a dot where the track ends
            let (dot, space) = (self.px16(T::SliderStopSize), self.px16(T::SliderStopSpace));
            disc16(t, todo[2] * 16 - space - dot / 2, Material::middle(bar).1, dot / 2, self.dim(self.rgb(T::SliderStop), s), self.smoothing());
        }
        t.set_clip(old);
    }

    /// The bar filled between two places, with a gap at each side of the filled part.
    fn progress(&self, t: &mut dyn Target, r: Rect, from: i32, to: i32) {
        let gap = self.px(T::ProgressGap);
        let (from, to) = (r[0] + from, r[0] + to);
        let (a, b) = (from.max(r[0]), to.min(r[2]));
        let piece = |t: &mut dyn Target, a: i32, b: i32, color: T| {
            if b > a {
                self.fill(t, [a, r[1], b, r[3]], Corners::FULL, self.rgb(color));
            }
        };
        if b <= a {
            return piece(t, r[0], r[2], T::ProgressRest);
        }
        piece(t, r[0], from - gap, T::ProgressRest);
        piece(t, a, b, T::ProgressDone);
        piece(t, to + gap, r[2], T::ProgressRest);
    }

    /// The two lines that run along a bar, with the bar in the pieces between them. Places are in sixteenths of a
    /// pixel, so that a slow line does not go in jumps.
    fn busy(&self, t: &mut dyn Target, r: Rect, clock: u32) {
        let (h, start, y) = ((r[3] - r[1]) * 16, r[0] * 16, Material::middle(r).1);
        self.busy_pieces(clock, (r[2] - r[0]) * 16, self.px16(T::ProgressGap), &mut |a, b, done| {
            // the round ends are inside of the piece
            let w = h.min(b - a);
            line16(t, (start + a + w / 2, y), (start + b - w / 2, y), w, self.rgb(if done { T::ProgressDone } else { T::ProgressRest }), self.smoothing());
        });
    }

    /// The middle of the line of a progress ring, its radius and its thickness, in sixteenths of a pixel.
    pub(crate) fn ring_of(&self, r: Rect) -> ((i32, i32), i32, i32) {
        let d = (r[2] - r[0]).min(r[3] - r[1]) * 16;
        let width = self.px16(T::RingWidth).min(d / 4).max(16);
        (Material::middle(r), (d - width) / 2, width)
    }

    /// The arc that turns, and the ring in what it leaves.
    fn busy_ring(&self, t: &mut dyn Target, r: Rect, clock: u32) {
        let (centre, radius, width) = self.ring_of(r);
        let (from, sweep) = busy_ring(clock);
        // the round ends go half of the width out of the arc: a turn is 2 pi r
        let gap = (self.px16(T::RingGap) + width) * 10430 / radius.max(1);
        if sweep + 2 * gap < ONE {
            sweep16(t, centre, radius, width, (i32::from(from) + sweep + gap) as u16, ONE - sweep - 2 * gap, self.rgb(T::ProgressRest), self.smoothing());
        }
        sweep16(t, centre, radius, width, from, sweep, self.rgb(T::ProgressDone), self.smoothing());
    }

    /// The dot at the end of a bar whose end is known.
    fn progress_stop(&self, t: &mut dyn Target, r: Rect) {
        let d = self.px16(T::ProgressStopSize).min((r[3] - r[1]) * 16);
        disc16(t, r[2] * 16 - d / 2, Material::middle(r).1, d / 2, self.rgb(T::ProgressStop), self.smoothing());
    }

    fn field(&self, t: &mut dyn Target, kind: FieldKind, notch: Option<(i16, i16)>, r: Rect, m: &Moving<'_>) {
        let s = m.state();
        // the text cursor and the line say that the user is in the field
        let sees = |s: State| s.only(State::HOT.with(State::DISABLED));
        let ink = self.rgb(T::SysOnSurface);
        match kind {
            FieldKind::Filled => {
                let shape = Corners::top(self.px(T::FilledFieldShape));
                let off = s.has(State::DISABLED);
                // the colour of the line, and whether it is the thick one
                let bar = |s: State| {
                    if s.has(State::ERROR) {
                        (T::FieldBarError, s.has(State::FOCUSED))
                    } else if s.has(State::FOCUSED) || s.has(State::OPEN) {
                        (T::FieldBarFocusColor, true)
                    } else {
                        (if s.has(State::HOT) { T::FieldBarHot } else { T::FieldBarColor }, false)
                    }
                };
                if off {
                    self.veil(t, r, shape, T::FilledFieldOff);
                } else {
                    self.layer(t, Layer { r, shape, face: Some((self.rgb(T::FilledFieldFace), 255)), ink, sees }, m);
                }
                let width = m.fade.measure(|s| self.px(if bar(s).1 && !off { T::FieldBarFocus } else { T::FieldBar })).max(1);
                t.fill([r[0], r[3] - width, r[2], r[3]], m.fade.mix(|s| self.rest(bar(s).0, T::FieldBarOff, s)));
            }
            FieldKind::Outlined => match notch {
                Some((start, w)) if w > 0 => {
                    // the border is drawn around the gap in three clips
                    let width = self.outline_width(&m.fade);
                    let (from, to) = (r[0] + i32::from(start), r[0] + i32::from(start) + i32::from(w));
                    let old = t.clip();
                    for part in [[r[0], r[1], from, r[1] + width], [to, r[1], r[2], r[1] + width], [r[0], r[1] + width, r[2], r[3]]] {
                        let clip = intersect(old, part);
                        if clip[2] > clip[0] && clip[3] > clip[1] {
                            t.set_clip(clip);
                            self.outline(t, r, &m.fade);
                        }
                    }
                    t.set_clip(old);
                }
                _ => self.outline(t, r, &m.fade),
            },
            FieldKind::Search => {
                let shape = Corners::all(self.px(T::SearchShape));
                if s.has(State::DISABLED) {
                    self.veil(t, r, shape, T::FilledFieldOff);
                } else {
                    self.layer(t, Layer { r, shape, face: Some((self.rgb(T::SearchFace), 255)), ink, sees }, m);
                }
                self.fading_line(t, r, shape, self.px(T::FieldLine), self.rgb(T::SysError), there(&m.fade, |s| s.has(State::ERROR)));
                self.focus(t, r, shape, m, false);
            }
        }
    }

    /// A row-like item: the chosen fill, the state layer and the focus ring inside it.
    fn item(&self, t: &mut dyn Target, r: Rect, look: Item, ink: Rgb, m: &Moving<'_>) {
        if chosen(m.state()) && m.state().has(State::DISABLED) {
            self.veil(t, r, look.shape, T::RowOff);
        } else {
            self.layer(t, Layer { r, shape: look.shape, face: self.cover(&m.fade, |s| chosen(s).then_some(look.on_face)), ink, sees: Layer::ALL }, m);
        }
        self.focus(t, r, look.shape, m, true);
    }

    /// The pill of an item of a rail or of a navigation bar: when it is chosen the fill grows from its middle, under the layer of the state, which is
    /// always of the whole pill.
    fn pill_item(&self, t: &mut dyn Target, r: Rect, look: Item, ink: Rgb, m: &Moving<'_>) {
        let share = m.fade.shape(State::SELECTED);
        let face = self.cover(&m.fade, |s| chosen(s).then_some(look.on_face));
        let (Some((color, alpha)), true) = (face, share != 0 && share != ONE) else { return self.item(t, r, look, ink, m) };
        // the same on both sides
        let less = part_of(r[2] - r[0], ONE - share).max(0) / 2;
        blend_round(t, [r[0] + less, r[1], r[2] - less, r[3]], look.shape, color, alpha, self.smoothing());
        self.layer(t, Layer { r, shape: look.shape, face: None, ink, sees: Layer::ALL }, m);
        self.focus(t, r, look.shape, m, true);
    }

    /// The line under the chosen tab: `r` is the tab, or where the line is between two of them.
    fn tab_bar(&self, t: &mut dyn Target, r: Rect, m: &Moving<'_>) {
        let w = r[2] - r[0];
        // as wide as the label but for 2 at each side, and at least 24
        let bar = (w - 2 * (self.px(T::UTabPad) + self.dp(2))).max(self.dp(24)).min(w);
        let x = mid(r[0], r[2], bar);
        let line = [x, r[3] - self.px(T::TabBar), x + bar, r[3]];
        self.fill(t, line, Corners::top(self.px(T::TabBarShape)), self.dim(self.rgb(T::TabBarColor), m.state()));
        // the focus ring of the tab is under it: what the line covered comes back
        let old = t.clip();
        t.set_clip(intersect(old, line));
        self.focus(t, r, Corners::all(self.px(T::TabShape)), m, true);
        t.set_clip(old);
    }

    /// The pill of an item with its icon above its label: around the icon, which is where the component puts it, with
    /// the label 2 px below and the two in the middle of the item.
    fn pill(&self, r: Rect, width: T, height: T) -> Rect {
        let (icon, line) = (self.px(T::IconSize), self.dp(self.text(TextRole::Small).line));
        let y = mid(r[1], r[3], icon + self.dp(2) + line).max(r[1]);
        let (w, h) = (self.px(width).min(r[2] - r[0]), self.px(height));
        let (x, y) = (mid(r[0], r[2], w), mid(y, y + icon, h));
        [x, y.max(r[1]), x + w, (y + h).min(r[3])]
    }

    pub(crate) fn common(&self, t: &mut dyn Target, part: Common, r: Rect, m: &Moving<'_>, colors: &[ColorRef]) {
        let (s, fade) = (m.state(), &m.fade);
        let (w, h) = (r[2] - r[0], r[3] - r[1]);
        let (line, line_color) = (self.px(T::DividerLine), self.rgb(T::DividerColor));
        let bottom_line = |t: &mut dyn Target| t.fill([r[0], r[3] - line, r[2], r[3]], line_color);
        let top_line = |t: &mut dyn Target| t.fill([r[0], r[1], r[2], r[1] + line], line_color);
        let round = |token| Corners::all(self.px(token));
        let ink = || self.ink_of(Part::Common(part), fade, colors);
        // a band or a mark with a state and nothing else
        let plain = |t: &mut dyn Target, shape: Corners, face: Option<T>| {
            self.layer(t, Layer { r, shape, face: face.map(|f| (self.rgb(f), 255)), ink: ink(), sees: Layer::ALL }, m);
        };
        if self.tool_part(t, part, r, m, colors) {
            return;
        }
        match part {
            Common::Button(kind) => self.button(t, (kind, ButtonForm::default()), r, m),
            Common::FormedButton(kind, form) => self.button(t, (kind, form), r, m),
            Common::JoinedButton { kind, form, place, joint } => self.joined(t, (kind, form), (place, joint), r, m),
            Common::IconButton(kind) => self.icon_button(t, (kind, ButtonForm::default()), r, m),
            Common::FormedIconButton(kind, form) => self.icon_button(t, (kind, form), r, m),
            Common::Fab | Common::FormedFab(..) => {
                let (kind, size) = if let Common::FormedFab(kind, size) = part { (kind, size) } else { Default::default() };
                let corner = match size {
                    FabSize::Regular => T::FabShape,
                    FabSize::Medium => T::FabMediumShape,
                    FabSize::Large => T::FabLargeShape,
                };
                let shape = round(corner);
                if s.has(State::DISABLED) {
                    self.veil(t, r, shape, T::FilledOff);
                } else {
                    let level = self.lifted(T::FabLevel, T::FabHotLevel, m);
                    self.elevate(t, r, self.px(corner), level);
                    plain(t, shape, Some(fab_look(kind).0));
                    self.edge_of(t, r, self.px(corner), level);
                }
                self.focus(t, r, shape, m, false);
            }
            Common::FabMenuClose(kind) | Common::FabMenuItem(kind) => {
                let close = matches!(part, Common::FabMenuClose(_));
                let radius = self.px(T::CornerFull).min(w.min(h) / 2);
                let shape = Corners::all(radius);
                if s.has(State::DISABLED) {
                    self.veil(t, r, shape, T::FilledOff);
                } else {
                    let level = self.lifted(if close { T::FabMenuCloseLevel } else { T::FabMenuItemLevel }, T::FabMenuHotLevel, m);
                    self.elevate(t, r, radius, level);
                    plain(t, shape, Some(fab_menu_look(kind, close).0));
                }
                self.focus(t, r, shape, m, false);
            }
            Common::ToolGroup => self.fill(t, r, round(T::IconButtonShape), self.rgb(T::SysSurfaceContainerHigh)),
            Common::Switch { position } => self.switch(t, position, r, m),
            Common::SliderTrack { value } => self.slider_track(t, value, r, s),
            Common::SliderThumb => self.thumb(t, r, m),
            Common::Progress { value } => {
                self.progress(t, r, 0, w * i32::from(value.min(1000)) / 1000);
                self.progress_stop(t, r);
            }
            Common::ProgressBusy { clock } => self.busy(t, r, clock),
            Common::ProgressRing { value } => self.wave_ring(t, r, value, 0, 0),
            Common::ProgressRingBusy { clock } => self.busy_ring(t, r, clock),
            Common::Field { kind, notch } => self.field(t, kind, notch, r, m),
            Common::WindowBack { caption, border } => {
                // the contents go up to a thin contour; a maximized window has square corners and no contour
                let border = border.max(0);
                let radius = if border > 0 { self.dp(WINDOW_RADIUS) } else { 0 };
                let bottom = (r[1] + border + caption).min(r[3]);
                if caption > 0 {
                    self.fill(t, [r[0], r[1], r[2], bottom], Corners::top(radius), self.caption_back(s, colors));
                }
                if border > 0 {
                    self.stroke(t, r, Corners::all(radius), border, line_color);
                }
            }
            // the buttons sit on the band itself
            Common::CaptionGroup | Common::SegmentTrack => {}
            Common::CaptionButton(button, _) => self.caption_button(t, button, r, m, colors),
            Common::TabStrip => bottom_line(t),
            Common::Tab(_) => {
                let shape = round(T::TabShape);
                plain(t, shape, None);
                // the line under the chosen one is a part of its own
                self.focus(t, r, shape, m, true);
            }
            Common::Mark(Mark::Tab) => self.tab_bar(t, r, m),
            Common::TabPanel => t.fill(r, self.rgb(T::UView)),
            Common::Segment(place) => self.connected(t, place, r, m),
            Common::Chip | Common::FormedChip(_) => {
                let form = if let Common::FormedChip(form) = part { form } else { ChipForm::default() };
                let radius = self.radius(r, m, |s| {
                    let rest = if chosen(s) { T::ChipOnShape } else if form.person { T::ChipPersonShape } else { T::ChipShape };
                    // as with the buttons, only what stays chosen changes under a press
                    if form.toggle { self.pressed_or(s, T::ChipPressed, rest) } else { rest }
                });
                let shape = Corners::all(radius);
                let off = s.has(State::DISABLED);
                let face = |s: State| if chosen(s) { Some(T::ChipOnFace) } else { form.elevated.then_some(T::ChipHighFace) };
                // one with nothing but an outline has no container to rise
                let contained = i32::from(there(fade, |s| face(s).is_some()));
                if contained > 0 && !off {
                    let mut level = if form.elevated { self.lifted(T::ChipHighLevel, T::ChipHighHotLevel, m) } else { self.lifted(T::ChipLevel, T::ChipHotLevel, m) };
                    // it comes and goes with the container
                    level.share = level.share * contained / 255;
                    self.elevate(t, r, radius, level);
                }
                let look = |s: State| (face(s), if chosen(s) { T::ChipOnInk } else { T::ChipInk }, face(s).map(|_| T::ChipOnOff));
                self.container(t, r, shape, look, m);
                if !form.elevated {
                    self.fading_line(t, r, shape, self.px(T::ChipLine), self.rest(T::ChipLineColor, T::ChipOffLine, s), there(fade, |s| !chosen(s)));
                }
                self.focus(t, r, shape, m, false);
            }
            Common::Avatar => {
                let shape = Corners::all(w.min(h) / 2);
                if s.has(State::DISABLED) { self.veil(t, r, shape, T::ChipOnOff) } else { self.fill(t, r, shape, self.rgb(T::AvatarFace)) }
            }
            Common::Badge => self.fill(t, r, Corners::FULL, self.rgb(T::BadgeFace)),
            Common::Card(kind) => {
                let (face, radius) = match kind {
                    CardKind::Elevated => (T::ElevatedCardFace, T::ElevatedCardShape),
                    CardKind::Filled => (T::FilledCardFace, T::FilledCardShape),
                    CardKind::Outlined => (T::OutlinedCardFace, T::OutlinedCardShape),
                    // apart by the colour alone, over the backdrop
                    CardKind::Pane => (T::UView, T::FilledCardShape),
                };
                let (shape, level) = (round(radius), self.lifted(T::ElevatedCardLevel, T::ElevatedCardHotLevel, m));
                if kind == CardKind::Elevated {
                    self.elevate(t, r, self.px(radius), level);
                }
                let face = fade.mix(|s| self.rgb(if chosen(s) { T::RowOnFace } else { face }));
                self.layer(t, Layer { r, shape, face: Some((face, 255)), ink: ink(), sees: Layer::ALL }, m);
                match kind {
                    CardKind::Elevated => self.edge_of(t, r, self.px(radius), level),
                    CardKind::Outlined => self.stroke(t, r, shape, self.px(T::OutlinedCardLine), self.rgb(T::OutlinedCardLineColor)),
                    CardKind::Filled | CardKind::Pane => {}
                }
                self.focus(t, r, shape, m, false);
            }
            Common::ListRow | Common::FormedRow(_) => self.row_of(t, r, if let Common::FormedRow(form) = part { form } else { RowForm { place: Place::Middle, segmented: false } }, m),
            // the rows of a grid touch, and go from side to side
            Common::GridRow => self.row_in(t, r, Corners::NONE, None, m),
            Common::RowDivider => self.line(t, r, T::RowLine, T::RowLineColor),
            Common::ColumnHeader(place) => {
                plain(t, Corners::NONE, Some(T::UView));
                bottom_line(t);
                if !place.is_last() {
                    t.fill([r[2] - line, r[1] + h / 4, r[2], r[3] - h / 4], line_color);
                }
                self.focus(t, r, Corners::NONE, m, true);
            }
            Common::Divider => {
                if w >= h {
                    self.line(t, r, T::DividerLine, T::DividerColor);
                } else {
                    let x = mid(r[0], r[2], line);
                    t.fill([x, r[1], x + line, r[3]], line_color);
                }
            }
            Common::ToolBar | Common::CommandBar => t.fill(r, self.rgb(T::ToolBarFace)),
            Common::StatusBar => {
                t.fill(r, self.rgb(T::SysSurfaceContainerLow));
                top_line(t);
            }
            Common::SideBar | Common::TaskPane => t.fill(r, self.rgb(T::USideBar)),
            Common::SideItem => self.item(t, r, Item { shape: round(T::RailShape), on_face: T::RailOnFace }, ink(), m),
            Common::RailItem => self.pill_item(t, self.pill(r, T::RailPillWidth, T::RailPillHeight), Item { shape: round(T::RailShape), on_face: T::RailOnFace }, ink(), m),
            Common::NavigationItem => self.pill_item(t, self.pill(r, T::NavPillWidth, T::NavPillHeight), Item { shape: round(T::NavShape), on_face: T::NavOnFace }, ink(), m),
            Common::NavigationBar => {
                t.fill(r, self.rgb(T::NavBarFace));
                top_line(t);
            }
            Common::Tooltip => self.fill(t, r, round(T::TooltipShape), self.rgb(T::TooltipFace)),
            Common::Snackbar => self.surface(t, r, self.px(T::SnackbarShape), self.rgb(T::SnackbarFace), T::SnackbarLevel),
            Common::Dialog { .. } => self.surface(t, r, self.px(T::DialogShape), self.rgb(T::DialogFace), T::DialogLevel),
            Common::PopupList => self.surface(t, r, self.px(T::MenusShape), self.rgb(T::MenusFace), T::MenuLevel),
            Common::BaselineMenu(menu) => self.baseline_menu(t, menu, r, m),
            Common::Scrim => blend(t, r, self.rgb(T::SysScrim), SCRIM),
            Common::ExpanderHeader => {
                plain(t, Corners::NONE, Some(T::UView));
                match there(fade, |s| !s.has(State::OPEN)) {
                    255 => bottom_line(t),
                    alpha => blend(t, [r[0], r[3] - line, r[2], r[3]], line_color, alpha),
                }
                self.focus(t, r, Corners::NONE, m, true);
            }
            Common::ExpanderBody => {
                t.fill(r, self.rgb(T::UView));
                bottom_line(t);
            }
            Common::TreeToggle => {
                plain(t, Corners::FULL, None);
                match fade.of(State::OPEN) {
                    0 => self.glyph(t, Glyph::Right, r, self.px(T::ButtonIconSize), ink()),
                    ONE => self.glyph(t, Glyph::Down, r, self.px(T::ButtonIconSize), ink()),
                    turned => self.arrow(t, Glyph::Right, r, self.px(T::ButtonIconSize), ink(), turned),
                }
                self.focus(t, r, Corners::FULL, m, true);
            }
            Common::CalendarDay => {
                let shape = round(T::DayShape);
                self.container(t, r, shape, |s| (chosen(s).then_some(T::DayOnFace), if chosen(s) { T::DayOnInk } else { T::DayInk }, chosen(s).then_some(T::RowOff)), m);
                if s.has(State::DEFAULT) {
                    self.fading_line(t, r, shape, self.px(T::TodayLine), self.dim(self.rgb(T::TodayLineColor), s), there(fade, |s| !chosen(s)));
                }
                self.focus(t, r, shape, m, true);
            }
            Common::TaskPaneHeader => self.item(t, r, Item { shape: round(T::RailShape), on_face: T::RailOnFace }, ink(), m),
            Common::TaskPaneBody => self.fill(t, r, round(T::FilledCardShape), self.rgb(T::UView)),
            Common::NavButton => {
                plain(t, Corners::FULL, None);
                self.focus(t, r, Corners::FULL, m, true);
            }
            Common::Breadcrumb => {
                self.fill(t, r, round(T::SearchShape), self.rgb(T::SearchFace));
                self.focus(t, r, round(T::SearchShape), m, false);
            }
            Common::BreadcrumbSegment => self.item(t, r, Item { shape: round(T::IconButtonShape), on_face: T::RowOnFace }, ink(), m),
            // `Common` may grow: leave a visible outline until it is designed
            _ => self.stroke(t, r, round(T::CornerExtraSmall), line, self.system(colors, index::BTNSHADOW)),
        }
    }
}

/// The scrim: 32 %.
const SCRIM: u8 = 82;
