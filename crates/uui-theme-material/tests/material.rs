// SPDX-License-Identifier: MPL-2.0

//! Contract of the tables, rules of painting and the reference sheets.

use uui_core::{Align, Env};
use uui_scene::{mid, shape::inset};
use uui_testkit::every::{BUTTONS, assert_last_header, assert_reach, assert_tiles_equal, every_part};
use uui_testkit::marks::{MARGIN, SCALES, extent, part_shot, weight_centre};
use uui_testkit::{BlockText, Shot, check, shot};
use uui_theme::*;
use uui_theme_material::{Material, Seed};

const DIR: &str = env!("CARGO_MANIFEST_DIR");

const STATES: [State; 9] =
    [State::NONE, State::HOT, State::PUSHED, State::FOCUSED, State::DISABLED, State::SELECTED, State::CHECKED, State::DEFAULT, State::ACTIVE];

fn flavours() -> [Material; 2] {
    [Material::new(Seed::Blue, false), Material::dense(Seed::Blue, false)]
}

fn common(part: Common) -> Part {
    Part::Common(part)
}

fn at_scale(mut theme: Material, scale: Scale) -> Material {
    theme.set_scale(scale);
    theme
}

/// The baseline scheme and the measures as Material publishes them (tokens 42.1.24): name, light, dark.
#[test]
fn colours_are_the_published_ones() {
    let table = [
        ("primary", 0x6750A4, 0xD0BCFF), ("on-primary", 0xFFFFFF, 0x381E72), ("primary-container", 0xEADDFF, 0x4F378B),
        ("on-primary-container", 0x4F378B, 0xEADDFF), ("secondary", 0x625B71, 0xCCC2DC), ("on-secondary", 0xFFFFFF, 0x332D41),
        ("secondary-container", 0xE8DEF8, 0x4A4458), ("on-secondary-container", 0x4A4458, 0xE8DEF8), ("tertiary", 0x7D5260, 0xEFB8C8),
        ("on-tertiary", 0xFFFFFF, 0x492532), ("tertiary-container", 0xFFD8E4, 0x633B48), ("on-tertiary-container", 0x633B48, 0xFFD8E4),
        ("error", 0xB3261E, 0xF2B8B5), ("on-error", 0xFFFFFF, 0x601410), ("error-container", 0xF9DEDC, 0x8C1D18),
        ("on-error-container", 0x8C1D18, 0xF9DEDC), ("surface", 0xFEF7FF, 0x141218), ("surface-dim", 0xDED8E1, 0x141218),
        ("surface-bright", 0xFEF7FF, 0x3B383E), ("surface-container-lowest", 0xFFFFFF, 0x0F0D13), ("surface-container-low", 0xF7F2FA, 0x1D1B20),
        ("surface-container", 0xF3EDF7, 0x211F26), ("surface-container-high", 0xECE6F0, 0x2B2930), ("surface-container-highest", 0xE6E0E9, 0x36343B),
        ("on-surface", 0x1D1B20, 0xE6E0E9), ("on-surface-variant", 0x49454F, 0xCAC4D0), ("surface-variant", 0xE7E0EC, 0x49454F),
        ("outline", 0x79747E, 0x938F99), ("outline-variant", 0xCAC4D0, 0x49454F), ("inverse-surface", 0x322F35, 0xE6E0E9),
        ("inverse-on-surface", 0xF5EFF7, 0x322F35), ("inverse-primary", 0xD0BCFF, 0x6750A4), ("shadow", 0, 0), ("scrim", 0, 0),
        ("primary-fixed-dim", 0xD0BCFF, 0xD0BCFF), ("on-primary-fixed", 0x21005D, 0x21005D), ("on-tertiary-fixed-variant", 0x633B48, 0x633B48),
    ];
    for (name, light, dark) in table {
        for (scheme, want) in [(false, light), (true, dark)] {
            let theme = Material::new(Seed::Purple, scheme);
            assert_eq!(theme.token(&format!("md.sys.color.{name}")), Some(Value::Color(want)), "{name} dark={scheme}");
        }
    }
    // the other seeds: tones 40 and 80 of their primary palette
    let seeds = [(Seed::Blue, 0x415F91, 0xAAC7FF), (Seed::Green, 0x3C6939, 0xA1D39A), (Seed::Red, 0x904A42, 0xFFB4AA), (Seed::Orange, 0x8D4E2A, 0xFFB690), (Seed::Teal, 0x00696D, 0x80D4D8)];
    for (seed, light, dark) in seeds {
        assert_eq!([false, true].map(|d| Material::new(seed, d).color(ColorRole::Accent)), [light, dark], "{seed:?}");
    }
}

/// Every measure at the four steps of density; what density does not touch has the same number four times.
#[test]
fn measures_are_the_published_ones_at_every_density() {
    let table = [
        (Size::Button, [40, 40, 32, 32]), (Size::ButtonPad, [16, 16, 12, 12]), (Size::ButtonGap, [8, 8, 4, 4]),
        (Size::IconButton, [40, 40, 32, 32]), (Size::IconButtonIcon, [24, 24, 20, 20]), (Size::Segment, [40, 40, 32, 32]), (Size::Field, [56, 52, 48, 44]),
        (Size::Select, [56, 52, 48, 44]), (Size::Chip, [32, 28, 24, 24]), (Size::Tab, [48, 44, 40, 36]), (Size::MenuItem, [44, 40, 36, 32]),
        (Size::Row, [56, 48, 40, 36]), (Size::Row2, [72, 64, 56, 52]), (Size::Row3, [88, 80, 72, 68]), (Size::TableRow, [52, 48, 44, 40]),
        (Size::TreeRow, [48, 44, 40, 36]), (Size::ColumnHeader, [56, 52, 48, 44]), (Size::ToolBar, [64, 60, 56, 52]),
        (Size::SideItem, [56, 52, 48, 44]), (Size::Rail, [96, 96, 80, 80]), (Size::RailItem, [64, 60, 56, 56]), (Size::CheckRow, [40, 36, 32, 28]),
    ];
    let fixed = [
        (Size::ButtonIcon, 20), (Size::Icon, 24), (Size::Fab, 56), (Size::FabPad, 16), (Size::FabGap, 8), (Size::FieldPad, 16), (Size::Check, 18), (Size::Radio, 20),
        (Size::SwitchWidth, 52), (Size::SwitchHeight, 32), (Size::SliderThumb, 4), (Size::SliderThumbHeight, 44), (Size::Progress, 4),
        (Size::RowPad, 16), (Size::MenuPad, 2), (Size::MenuPadX, 2), (Size::MenuSeparator, 17), (Size::SideBar, 220), (Size::NavigationBar, 64),
        (Size::CalendarDay, 40), (Size::CalendarDayWidth, 40), (Size::CardPad, 16), (Size::DialogPad, 24),
    ];
    let corners = [
        (Corner::Button, i32::MAX), (Corner::IconButton, i32::MAX), (Corner::Fab, 16), (Corner::Field, 4), (Corner::Chip, 12), (Corner::Segment, i32::MAX),
        (Corner::Check, 2), (Corner::Card, 12), (Corner::Dialog, 28), (Corner::Menu, 16), (Corner::MenuItem, 12), (Corner::Row, 4),
        (Corner::SideItem, i32::MAX), (Corner::Tooltip, 4), (Corner::Snackbar, 4),
    ];
    let texts = [
        (TextRole::Body, (14, 20, 400)), (TextRole::Button, (14, 20, 500)), (TextRole::Menu, (14, 20, 500)), (TextRole::Small, (12, 16, 400)),
        (TextRole::Title, (22, 28, 500)), (TextRole::Headline, (24, 32, 500)), (TextRole::Strong, (14, 20, 700)),
    ];
    for step in 0..4 {
        let theme = Material::new(Seed::Purple, false).density(step);
        for (size, want) in table.iter().copied().chain(fixed.map(|(s, v)| (s, [v; 4]))) {
            assert_eq!(theme.size(size), want[usize::from(step)], "{size:?} at {step}");
        }
        for (corner, want) in corners {
            assert_eq!(theme.corner(corner), want, "{corner:?} at {step}");
        }
        for (role, want) in texts {
            let t = theme.text(role);
            assert_eq!((t.size, t.line, t.weight), want, "{role:?} at {step}");
        }
        assert_eq!(theme.field_label() == FieldLabel::Above, step >= 2);
    }
    assert_eq!(Material::dense(Seed::Blue, true).token("md.density"), Some(Value::Number(2)));
    let theme = Material::new(Seed::Blue, false);
    let numbers = [
        ("md.sys.state.hover.state-layer-opacity", 80), ("md.sys.state.focus.state-layer-opacity", 100), ("md.sys.state.pressed.state-layer-opacity", 100),
        ("md.sys.state.disabled.state-layer-opacity", 380), ("md.comp.button.filled.disabled.container.opacity", 100),
        ("md.ripple.grow.duration", 1080), ("md.ripple.fade-out.duration", 750), ("md.ripple.opacity", 100),
    ];
    for (name, want) in numbers {
        assert_eq!(theme.token(name), Some(Value::Number(want)), "{name}");
    }
    for (name, want) in [("thickness", 3), ("outer-offset", 2), ("inner-offset", -3)] {
        assert_eq!(theme.token(&format!("md.sys.state.focus-indicator.{name}")), Some(Value::Px(want)));
    }
}

/// Another value of the same kind.
fn other(v: Value) -> Value {
    match v {
        Value::Px(i32::MAX) => Value::Px(3),
        Value::Px(v) => Value::Px(v + 1),
        Value::Color(c) => Value::Color(c ^ 0x0012_3456),
        Value::Number(v) => Value::Number(if v == 0 { 1 } else { v - 1 }),
        Value::Motion(_) => Value::Motion(Motion::Off),
    }
}

#[test]
fn every_token_can_be_read_set_and_given_back() {
    let mut theme = Material::dense(Seed::Purple, false);
    let names: Vec<String> = theme.own_tokens().into_iter().map(String::from).chain(Token::all().map(Token::name)).collect();
    assert!(names.len() > 400, "{}", names.len());
    let mut sorted = names.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(sorted.len(), names.len(), "a name twice");
    for name in &names {
        let before = theme.token(name).unwrap_or_else(|| panic!("{name} is not read"));
        let new = other(before);
        assert!(theme.set_token(name, Some(new)), "{name} = {new}");
        assert_eq!(theme.token(name), Some(new), "{name}");
        let wrong = if matches!(before, Value::Color(_)) { Value::Px(1) } else { Value::Color(1) };
        assert!(!theme.set_token(name, Some(wrong)), "{name} took {wrong}");
        assert_eq!(theme.token(name), Some(new), "{name} after a wrong value");
        assert!(theme.set_token(name, None) && theme.token(name) == Some(before), "{name} back");
    }
    for steps in [-1, 4, i32::MAX] {
        assert!(!theme.set_token("md.density", Some(Value::Number(steps))), "{steps}");
    }
    assert!(!theme.set_token("md.comp.button.small.container.heigth", Some(Value::Px(1))));
    assert_eq!(theme.token("md.sys.color.none"), None);
    // our names inside the table are not told as Material's
    assert!(theme.own_tokens().iter().all(|n| n.starts_with("md.")));
}

#[test]
fn a_token_goes_back_to_what_the_theme_was_built_with() {
    let mut dense = Material::dense(Seed::Purple, false);
    assert!(dense.set_token("md.density", Some(Value::Number(1))));
    assert_eq!(dense.size(Size::Button), 40);
    assert!(dense.set_token("md.density", None));
    assert_eq!((dense.size(Size::Button), dense.name()), (32, "Material dense"));
    let mut low = Material::new(Seed::Purple, false).low_resolution_corners(true);
    assert!(low.set_token("uui.effect.smooth", Some(Value::Number(1))));
    assert_eq!(low.effect(Effect::Smooth), 1);
    assert!(low.set_token("uui.effect.smooth", None));
    assert_eq!(low.effect(Effect::Smooth), 0);
}

#[test]
fn a_menu_stands_out_from_what_it_opens_over() {
    for seed in Seed::ALL {
        for dark in [false, true] {
            let theme = Material::new(seed, dark);
            let menu = shot(60, 40, 0, |t| {
                theme.draw(t, Part::MenuPopup, [0, 0, 60, 40], State::NONE, theme.default_colors());
            });
            let (window, view) = (theme.color(ColorRole::Window), theme.color(ColorRole::View));
            assert!(menu.at(30, 20) != window && menu.at(30, 20) != view && window != view, "{seed:?} dark={dark}");
        }
    }
}

/// The tokens `md.comp.button.<size>.*` and `md.comp.icon-button.<size>.*` of 42.1.24, and what comes from them.
#[test]
fn buttons_have_the_published_sizes() {
    use ButtonSize::{Large, Medium, Small, XLarge, XSmall};
    let theme = Material::new(Seed::Purple, false);
    // height, space on each side, icon, gap; size, line and weight of the label; outline; corner of the square one, pressed
    let table = [
        (XSmall, "xsmall", [32, 12, 20, 4], [14, 20, 500], 1, 12, 8), (Small, "small", [40, 16, 20, 8], [14, 20, 500], 1, 12, 8),
        (Medium, "medium", [56, 24, 24, 8], [16, 24, 500], 1, 16, 12), (Large, "large", [96, 48, 32, 12], [24, 32, 400], 2, 28, 16),
        (XLarge, "xlarge", [136, 64, 40, 16], [32, 40, 400], 3, 28, 16),
    ];
    for (size, name, measures, text, line, square, pressed) in table {
        let m = theme.button(Some(size));
        assert_eq!([m.height, m.pad, m.icon, m.gap], measures, "{name}");
        let t = theme.text(m.text);
        assert_eq!([t.size, t.line, i32::from(t.weight)], text, "{name}");
        for comp in ["button", "icon-button"] {
            let px = |rest: &str| theme.token(&format!("md.comp.{comp}.{name}.{rest}"));
            assert_eq!(px("outlined.outline.width"), Some(Value::Px(line)), "{comp} {name}");
            assert_eq!([px("container.shape.square"), px("selected.container.shape.round")], [Some(Value::Px(square)); 2], "{comp} {name}");
            assert_eq!([px("container.shape.round"), px("selected.container.shape.square")], [Some(Value::Px(i32::MAX)); 2], "{comp} {name}");
            assert_eq!(px("pressed.container.shape"), Some(Value::Px(pressed)), "{comp} {name}");
        }
    }
    // height and icon; narrow, default and wide
    let icons = [(XSmall, 32, 20, [28, 32, 40]), (Small, 40, 24, [32, 40, 52]), (Medium, 56, 24, [48, 56, 72]), (Large, 96, 32, [64, 96, 128]), (XLarge, 136, 40, [104, 136, 184])];
    for (size, height, icon, widths) in icons {
        for (width, want) in [IconButtonWidth::Narrow, IconButtonWidth::Default, IconButtonWidth::Wide].into_iter().zip(widths) {
            assert_eq!(theme.icon_button(Some(size), width), IconButtonMeasures { height, width: want, icon }, "{size:?} {width:?}");
        }
    }
    // without a size it is the one in use
    let dense = Material::dense(Seed::Purple, false);
    for (theme, size) in [(&theme, Small), (&dense, XSmall)] {
        assert_eq!(theme.button(None), theme.button(Some(size)));
        for width in [IconButtonWidth::Narrow, IconButtonWidth::Default, IconButtonWidth::Wide] {
            assert_eq!(theme.icon_button(None, width), theme.icon_button(Some(size), width));
        }
    }
}

/// Colour and opacity of each state, from the tokens: the layer over the container, and the container of what is disabled.
#[test]
fn a_state_is_a_colour_at_an_opacity() {
    let over = |under: u32, ink: u32, share: u8| uui_scene::shape::mix(under, ink, share);
    let near = |a: u32, b: u32| (0..3).all(|i| (a >> (8 * i) & 0xFF).abs_diff(b >> (8 * i) & 0xFF) <= 1);
    let (hover, press, off, faint) = (20, 26, 26, 97); // 8 %, 10 %, 10 % and 38 % of 255
    for dark in [false, true] {
        let theme = Material::new(Seed::Purple, dark);
        let color = |name: &str| match theme.token(&format!("md.sys.color.{name}")) { Some(Value::Color(c)) => c, other => panic!("{name}: {other:?}") };
        let surface = color("surface");
        let at = |part: Common, s: State| part_shot(&theme, common(part), (90, 40), s, surface).at(MARGIN + 45, MARGIN + 20);
        let ink = |part: Common, s: State| uui_theme::rgb(theme.label(common(part), s, theme.default_colors()).color);
        let toggle = |kind, on: bool| (Common::FormedButton(kind, ButtonForm { toggle: true, ..ButtonForm::default() }), State::NONE.when(on, State::CHECKED));
        let plain = |kind| (Common::Button(kind), State::NONE);
        let icon = |kind, on: bool| (Common::FormedIconButton(kind, ButtonForm { toggle: true, ..ButtonForm::default() }), State::NONE.when(on, State::CHECKED));
        // part, container (none is the surface), content, whether it has a container when disabled
        let table = [
            (plain(ButtonKind::Filled), "primary", "on-primary", true), (plain(ButtonKind::Tonal), "secondary-container", "on-secondary-container", true),
            (plain(ButtonKind::Elevated), "surface-container-low", "primary", true), (plain(ButtonKind::Outlined), "surface", "on-surface-variant", true),
            (plain(ButtonKind::Text), "surface", "primary", true),
            (toggle(ButtonKind::Filled, false), "surface-container", "on-surface-variant", true), (toggle(ButtonKind::Filled, true), "primary", "on-primary", true),
            (toggle(ButtonKind::Tonal, true), "secondary", "on-secondary", true), (toggle(ButtonKind::Elevated, true), "primary", "on-primary", true),
            (toggle(ButtonKind::Outlined, true), "inverse-surface", "inverse-on-surface", true),
            (icon(IconButtonKind::Standard, false), "surface", "on-surface-variant", false), (icon(IconButtonKind::Standard, true), "surface", "primary", false),
            (icon(IconButtonKind::Filled, false), "surface-container", "on-surface-variant", true), (icon(IconButtonKind::Filled, true), "primary", "on-primary", true),
            (icon(IconButtonKind::Tonal, false), "secondary-container", "on-secondary-container", true), (icon(IconButtonKind::Tonal, true), "secondary", "on-secondary", true),
            (icon(IconButtonKind::Outlined, false), "surface", "on-surface-variant", false), (icon(IconButtonKind::Outlined, true), "inverse-surface", "inverse-on-surface", true),
        ];
        for ((part, s), face, label, veiled) in table {
            let (face, label) = (color(face), color(label));
            let what = format!("{part:?} {s:?} dark={dark}");
            assert!(near(at(part, s), face), "{what}");
            assert_eq!(ink(part, s), label, "{what}");
            assert!(near(at(part, s.with(State::HOT)), over(face, label, hover)), "{what} hovered");
            assert!(near(at(part, s.with(State::FOCUSED)), over(face, label, press)), "{what} focused");
            assert!(near(at(part, s.with(State::HOT).with(State::PUSHED)), over(face, label, press)), "{what} pressed");
            let veil = if veiled { over(surface, color("on-surface"), off) } else { surface };
            assert!(near(at(part, s.with(State::DISABLED)), veil), "{what} disabled");
            assert!(near(ink(part, s.with(State::DISABLED)), over(veil, color("on-surface"), faint)), "{what} disabled content");
        }
    }
}

#[test]
fn a_change_reaches_what_points_to_it() {
    let mut theme = Material::new(Seed::Purple, false);
    let set = |theme: &mut Material, name: &str, v| assert!(theme.set_token(name, v), "{name}");
    let fill = |theme: &Material, part, state| part_shot(theme, common(part), (60, 40), state, 0xFFFFFF).at(MARGIN + 30, MARGIN + 20);
    set(&mut theme, "md.sys.color.primary", Some(Value::Color(0x112233)));
    assert_eq!(fill(&theme, Common::Button(ButtonKind::Filled), State::NONE), 0x112233);
    assert_eq!(fill(&theme, Common::CalendarDay, State::SELECTED), 0x112233);
    assert_eq!(theme.color(ColorRole::Link), 0x112233);
    set(&mut theme, "md.ref.palette.primary40", Some(Value::Color(0x445566)));
    assert_eq!(theme.color(ColorRole::Accent), 0x112233, "the role was changed itself");
    set(&mut theme, "md.sys.color.primary", None);
    assert_eq!(theme.color(ColorRole::Accent), 0x445566);
    set(&mut theme, "md.sys.shape.corner.medium", Some(Value::Px(5)));
    assert_eq!(theme.corner(Corner::Card), 5);

    // the button in use and the published size it takes: the most specific wins
    let height = "md.comp.button.small.container.height";
    set(&mut theme, "uui.size.button", Some(Value::Px(50)));
    assert_eq!((theme.size(Size::Button), theme.token(height)), (50, Some(Value::Px(40))), "the published size stays as published");
    set(&mut theme, height, Some(Value::Px(60)));
    assert_eq!((theme.size(Size::Button), theme.token("uui.size.button")), (60, Some(Value::Px(60))));
    set(&mut theme, "uui.size.button", Some(Value::Px(51)));
    assert_eq!(theme.size(Size::Button), 60);
    set(&mut theme, height, None);
    assert_eq!(theme.size(Size::Button), 51);
    set(&mut theme, "uui.corner.card", Some(Value::Px(1)));
    for kind in ["filled", "elevated", "outlined"] {
        assert_eq!(theme.token(&format!("md.comp.{kind}-card.container.shape")), Some(Value::Px(1)));
    }
    // a scale converts and does not change what is told
    theme.set_scale(Scale::ratio(3, 2));
    assert_eq!(theme.size(Size::Button), 51);
}

#[test]
fn a_part_is_painted_inside_its_rectangle_or_within_the_spill() {
    const BACK: u32 = 0x00FF_00FF;
    // a shadow or the circle of a state goes out of these; the focus ring, out of what is not a row
    let raised = |p: Part| {
        matches!(p, Part::MenuPopup | Part::CheckBox | Part::RadioButton | Part::Common(Common::BaselineMenu(MenuPart::Popup) | Common::Dialog { .. } | Common::Snackbar | Common::PopupList | Common::Fab | Common::Switch { .. } | Common::Card(CardKind::Elevated) | Common::Button(ButtonKind::Elevated | ButtonKind::Filled | ButtonKind::Tonal) | Common::FormedButton(ButtonKind::Elevated | ButtonKind::Filled, _)
            | Common::Chip | Common::FormedChip(_) | Common::FormedFab(..) | Common::FabMenuClose(_) | Common::FabMenuItem(_) | Common::JoinedButton { kind: ButtonKind::Tonal | ButtonKind::Filled | ButtonKind::Elevated, .. }
            | Common::LooseBar { .. } | Common::Gallery { open: true } | Common::Ribbon { over: true }))
    };
    let ringed = |p: Part| {
        matches!(p, Part::PushButton | Part::Common(Common::Button(_) | Common::FormedButton(..) | Common::IconButton(_) | Common::FormedIconButton(..) | Common::JoinedButton { .. } | Common::SliderThumb | Common::Chip | Common::Segment(_) | Common::Card(_) | Common::Breadcrumb | Common::Field { kind: FieldKind::Search, .. }
            | Common::Tool { .. } | Common::ToolBox | Common::LooseClose | Common::GalleryTile))
    };
    for theme in flavours() {
        for part in every_part() {
            if matches!(part, Part::Common(c) if !theme.draws(c)) {
                assert!(matches!(part, Part::Common(Common::MenuTitle | Common::SpinButton { .. } | Common::Select { .. } | Common::Combo { .. } | Common::ListFrame)) || matches!(part, Part::Common(c) if c.is_rare()));
                continue;
            }
            for state in STATES {
                for r in [[30, 30, 126, 70], [30, 30, 46, 46], [30, 30, 32, 100]] {
                    let image = shot(156, 130, BACK, |t| assert_eq!(theme.draw(t, part, r, state, theme.default_colors()), Drawn::Done));
                    let out = if raised(part) || state == State::FOCUSED && ringed(part) { theme.spill() } else { 0 };
                    let most = inset(r, -out);
                    let painted = extent(&image, |c| c != BACK).unwrap_or(r);
                    assert!((0..2).all(|i| painted[i] >= most[i] && painted[i + 2] <= most[i + 2]), "{part:?} {state:?} {r:?}: {painted:?}");
                }
            }
        }
    }
}

/// Only what has a shadow or a circle around it reaches farther than the focus
/// ring, so a hover repaints little more than the control; and what a part
/// says is enough for its ring, which would be cut there.
#[test]
fn parts_stay_within_what_they_say() {
    for mut theme in flavours() {
        assert_reach(&mut theme);
        let button = common(Common::Button(ButtonKind::Filled));
        assert_eq!((theme.reach(button), theme.reach(common(Common::ListRow)), theme.reach(Part::MenuItem)), (5, 0, 0));
        assert!(theme.reach(common(Common::Fab)) > 5 && theme.reach(common(Common::Dialog { foot: 0 })) > 5);
        // those where the picture has room for it
        for scale in SCALES.into_iter().filter(|s| s.px(5) <= MARGIN) {
            let theme = at_scale(theme.clone(), scale);
            let ring = scale.px(2) + scale.stroke(3);
            for part in [button, Part::PushButton, common(Common::Chip), common(Common::Card(CardKind::Filled))] {
                let e = extent(&part_shot(&theme, part, (90, 60), State::FOCUSED, 0xFFFFFE), |c| c != 0xFFFFFE).unwrap();
                assert_eq!(e, [MARGIN - ring, MARGIN - ring, MARGIN + 90 + ring, MARGIN + 60 + ring], "{part:?} at {scale:?}");
            }
        }
    }
}

/// The glyph of a window button follows the scale and not the height of the
/// button, which a personality may give another one.
#[test]
fn the_glyph_of_a_window_button_does_not_grow_with_the_row() {
    for scale in SCALES {
        let theme = at_scale(flavours()[0].clone(), scale);
        let shape = theme.caption().scaled(scale);
        for button in shape.order {
            let size = |h| {
                let image = part_shot(&theme, common(Common::CaptionButton(*button, Place::Middle)), (shape.width, h), State::ACTIVE, 0xFFFFFF);
                let e = extent(&image, |c| c != 0xFFFFFF).unwrap();
                (e[2] - e[0], e[3] - e[1])
            };
            let ((w, h), (tall_w, tall_h)) = (size(shape.button_height), size(2 * shape.button_height));
            // a middle between two pixels takes one more of them
            assert!(w == tall_w && (h - tall_h).abs() <= 1, "{button:?} at {scale:?}");
        }
    }
}

/// Relative luminance with gamma 2, scaled to 65025.
fn luminance(c: u32) -> u64 {
    let sq = |s: u32| u64::from((c >> s & 0xFF) * (c >> s & 0xFF));
    (2126 * sq(16) + 7152 * sq(8) + 722 * sq(0)) / 10000
}

#[test]
fn labels_read_on_what_is_painted() {
    // parts whose label is on the part itself
    let labelled = [
        Common::Button(ButtonKind::Filled), Common::Button(ButtonKind::Tonal), Common::Button(ButtonKind::Outlined),
        Common::Button(ButtonKind::Text), Common::Button(ButtonKind::Elevated), Common::IconButton(IconButtonKind::Filled),
        Common::IconButton(IconButtonKind::Tonal), Common::IconButton(IconButtonKind::Standard), Common::Fab, Common::Segment(Place::Middle),
        Common::Chip, Common::Badge, Common::ListRow, Common::Tab(Place::Only), Common::SideItem, Common::Tooltip, Common::Snackbar,
        Common::Card(CardKind::Filled), Common::CalendarDay, Common::ColumnHeader(Place::Middle),
    ];
    {
        for seed in Seed::ALL {
            for dark in [false, true] {
                let theme = Material::new(seed, dark);
                let mut all: Vec<(Part, State)> = vec![(Part::MenuItem, State::CHECKED), (Part::MenuItem, State::SELECTED), (Part::Caption, State::ACTIVE), (Part::Caption, State::NONE)];
                for part in labelled {
                    all.extend([State::NONE, State::HOT, State::PUSHED, State::SELECTED].map(|s| (Part::Common(part), s)));
                }
                for (part, state) in all {
                    let back = theme.color(ColorRole::Window);
                    let image = shot(120, 60, back, |t| {
                        theme.draw(t, part, [10, 10, 110, 50], state, theme.default_colors());
                    });
                    let ink = rgb(theme.label(part, state, theme.default_colors()).color);
                    let (a, b) = (luminance(ink) + 3251, luminance(image.at(60, 30)) + 3251);
                    let ratio = a.max(b) * 100 / a.min(b);
                    assert!(ratio >= 300, "{seed:?} dark={dark} {part:?} {state:?}: {ratio}");
                }
                // beside the glyph, in the circle of the pointer
                for (b, state) in BUTTONS.iter().flat_map(|b| [State::NONE, State::ACTIVE, State::ACTIVE.with(State::HOT), State::ACTIVE.with(State::PUSHED)].map(|s| (*b, s))) {
                    let image = shot(120, 60, 0, |t| {
                        theme.draw(t, Part::Caption, [0, 0, 120, 60], state, theme.default_colors());
                        theme.draw(t, Part::CaptionButton(b), [10, 10, 110, 50], state, theme.default_colors());
                    });
                    let ink = rgb(theme.label(Part::CaptionButton(b), state, theme.default_colors()).color);
                    let (a, b2) = (luminance(ink) + 3251, luminance(image.at(48, 30)) + 3251);
                    let ratio = a.max(b2) * 100 / a.min(b2);
                    assert!(ratio >= 300, "{seed:?} dark={dark} {b:?} {state:?}: {ratio}");
                }
            }
        }
    }
}

#[test]
fn system_coloured_parts_follow_the_table() {
    let theme = Material::new(Seed::Blue, false);
    let mut colors = theme.default_colors().to_vec();
    colors[15] = 0x0000_00FF; // COLOR_BTNFACE, red as a COLORREF
    let image = shot(10, 10, 0, |t| {
        theme.draw(t, Part::DialogFace, [0, 0, 10, 10], State::NONE, &colors);
    });
    assert_eq!(image.at(5, 5), 0x00FF_0000);
    // a shorter table falls back to ours
    let image = shot(10, 10, 0, |t| {
        theme.draw(t, Part::DialogFace, [0, 0, 10, 10], State::NONE, &colors[..3]);
    });
    assert_eq!(image.at(5, 5), theme.color(ColorRole::Window));
}

#[test]
fn low_resolution_corners_use_no_intermediate_colour() {
    for (low, expected) in [(true, 2), (false, 3)] {
        let theme = Material::new(Seed::Blue, false).low_resolution_corners(low);
        let image = shot(60, 40, 0x00FF_FFFF, |t| {
            theme.draw(t, Part::Common(Common::Button(ButtonKind::Filled)), [4, 4, 56, 36], State::NONE, theme.default_colors());
        });
        let mut colours = image.pixels.clone();
        colours.sort_unstable();
        colours.dedup();
        assert!(if low { colours.len() == expected } else { colours.len() >= expected }, "{low}: {}", colours.len());
    }
}

// ---------- the sheets ----------

struct Sheet<'a> {
    env: Env,
    t: &'a mut dyn Target,
}

impl Sheet<'_> {
    /// A part and, on it, a label as a component would draw it.
    fn part(&mut self, part: Part, r: Rect, s: State, text: &str) {
        self.env.part(self.t, part, r, s);
        if !text.is_empty() {
            self.env.label_text(self.t, TextRole::Button, part, s, text, r, Align::Centre);
        }
    }

    fn common(&mut self, part: Common, r: Rect, s: State, text: &str) {
        self.part(Part::Common(part), r, s, text);
    }

    fn name(&mut self, text: &str, x: i32, y: i32) {
        let c = self.env.style.color(ColorRole::TextDim);
        self.env.draw_text(self.t, TextRole::Small, text, [x, y, x + 200, y + 16], Align::Start, c);
    }
}

const COLUMNS: [State; 6] = [State::NONE, State::HOT, State::PUSHED, State::FOCUSED, State::DISABLED, State::SELECTED];
/// The sheet is as tall as the flavour's controls need.
fn sheet_size(theme: &Material) -> (i32, i32) {
    (760, if theme.size(Size::Button) == 40 { 1830 } else { 1640 })
}

fn controls(t: &mut dyn Target, theme: &Material) {
    let env = Env::new(Box::new(theme.clone()), Box::new(theme.clone()), Box::<BlockText>::default());
    let mut sh = Sheet { env, t };
    let size = |s| theme.size(s);
    let sheet = sheet_size(theme);
    sh.t.fill([0, 0, sheet.0, sheet.1], theme.color(ColorRole::Window));
    let mut y = 8;
    let cell = |i: usize| 100 + i as i32 * 108;
    // buttons and the other rows that go through every state
    let rows: [(&str, Common, i32, i32, &str); 14] = [
        ("filled", Common::Button(ButtonKind::Filled), 96, size(Size::Button), "Filled"),
        ("tonal", Common::Button(ButtonKind::Tonal), 96, size(Size::Button), "Tonal"),
        ("outlined", Common::Button(ButtonKind::Outlined), 96, size(Size::Button), "Outlined"),
        ("text", Common::Button(ButtonKind::Text), 96, size(Size::Button), "Text"),
        ("elevated", Common::Button(ButtonKind::Elevated), 96, size(Size::Button), "Elevated"),
        ("icon std", Common::IconButton(IconButtonKind::Standard), size(Size::IconButton), size(Size::IconButton), "A"),
        ("icon filled", Common::IconButton(IconButtonKind::Filled), size(Size::IconButton), size(Size::IconButton), "A"),
        ("icon tonal", Common::IconButton(IconButtonKind::Tonal), size(Size::IconButton), size(Size::IconButton), "A"),
        ("icon outl.", Common::IconButton(IconButtonKind::Outlined), size(Size::IconButton), size(Size::IconButton), "A"),
        ("fab", Common::Fab, size(Size::Fab), size(Size::Fab), "+"),
        ("chip", Common::Chip, 80, size(Size::Chip), "Chip"),
        ("tab", Common::Tab(Place::Only), 90, size(Size::Tab), "Tab"),
        ("list row", Common::ListRow, 100, size(Size::Row), "Row"),
        ("side item", Common::SideItem, 100, size(Size::SideItem), "Side"),
    ];
    for (name, part, w, h, text) in rows {
        sh.name(name, 8, y + 6);
        for (i, s) in COLUMNS.iter().enumerate() {
            let r = [cell(i), y, cell(i) + w, y + h];
            sh.common(part, r, *s, text);
            if matches!(part, Common::Tab(_)) && s.has(State::SELECTED) {
                sh.common(Common::Mark(Mark::Tab), r, *s, "");
            }
        }
        y += h + 6;
    }
    // check box, radio, switch
    for (name, part, more) in [("check", Part::CheckBox, State::NONE), ("checked", Part::CheckBox, State::CHECKED), ("mixed", Part::CheckBox, State::MIXED), ("radio", Part::RadioButton, State::NONE), ("radio on", Part::RadioButton, State::CHECKED)] {
        let cb = theme.preferred(part).unwrap().0;
        sh.name(name, 8, y);
        for (i, s) in COLUMNS.iter().enumerate() {
            sh.part(part, [cell(i), y, cell(i) + cb, y + cb], s.with(more), "");
        }
        y += cb + 26;
    }
    let (sw, sh_) = (size(Size::SwitchWidth), size(Size::SwitchHeight));
    for (name, position) in [("switch off", 0), ("switch on", 1000)] {
        sh.name(name, 8, y);
        for (i, s) in COLUMNS.iter().enumerate() {
            sh.common(Common::Switch { position }, [cell(i), y, cell(i) + sw, y + sh_], *s, "");
        }
        y += sh_ + 6;
    }
    // slider, as the component places it
    sh.name("slider", 8, y + 4);
    let (tw, th) = (size(Size::SliderThumb), size(Size::SliderThumbHeight));
    for (i, s) in COLUMNS.iter().take(5).enumerate() {
        let x = cell(i);
        sh.common(Common::SliderTrack { value: 400 }, [x, y, x + 96, y + th], *s, "");
        let at = x + (96 - tw) * 400 / 1000;
        sh.common(Common::SliderThumb, [at, y, at + tw, y + th], *s, "");
    }
    y += th + 8;
    sh.name("progress", 8, y);
    let p = size(Size::Progress);
    for (i, part) in [Common::Progress { value: 0 }, Common::Progress { value: 600 }, Common::Progress { value: 1000 }, Common::ProgressBusy { clock: 800 }].into_iter().enumerate() {
        sh.common(part, [cell(i), y + 4, cell(i) + 96, y + 4 + p], State::NONE, "");
    }
    sh.common(Common::ProgressRing { value: 650 }, [cell(4), y - 6, cell(4) + 32, y + 26], State::NONE, "");
    sh.common(Common::ProgressRingBusy { clock: 320 }, [cell(5), y - 6, cell(5) + 32, y + 26], State::NONE, "");
    y += 36;
    // fields
    let f = size(Size::Field);
    for (name, kind) in [("filled", FieldKind::Filled), ("outlined", FieldKind::Outlined), ("search", FieldKind::Search)] {
        sh.name(name, 8, y + 6);
        for (i, s) in [State::NONE, State::HOT, State::FOCUSED, State::ERROR, State::DISABLED, State::FOCUSED].iter().enumerate() {
            let notch = (kind == FieldKind::Outlined && i == 5).then_some((12, 40));
            sh.common(Common::Field { kind, notch }, [cell(i), y, cell(i) + 100, y + f], *s, "Value");
        }
        y += f + 6;
    }
    // segments, menu, scroll bars
    sh.name("segments", 8, y + 6);
    let seg = size(Size::Segment);
    for (i, (label, s)) in [("Day", State::NONE), ("Week", State::SELECTED), ("Month", State::HOT), ("Year", State::DISABLED)].into_iter().enumerate() {
        let x = 100 + i as i32 * 72;
        sh.common(Common::Segment(Place::of(i, 4)), [x, y, x + 72, y + seg], s, label);
    }
    for (i, s) in [State::NONE, State::SELECTED, State::DISABLED].into_iter().enumerate() {
        let x = 410 + i as i32 * 40;
        sh.common(Common::CalendarDay, [x, y, x + seg, y + seg], s, "12");
    }
    sh.common(Common::CalendarDay, [530, y, 530 + seg, y + seg], State::DEFAULT, "13");
    for (i, s) in [State::NONE, State::OPEN, State::HOT].into_iter().enumerate() {
        let x = 580 + i as i32 * 30;
        sh.common(Common::TreeToggle, [x, y + 4, x + 24, y + 28], s, "");
    }
    sh.common(Common::Badge, [690, y + 4, 708, y + 20], State::NONE, "3");
    sh.common(Common::Badge, [720, y + 8, 728, y + 16], State::NONE, "");
    y += seg + 10;
    // menu
    let item = size(Size::MenuItem);
    let height = 2 * size(Size::MenuPad) + 4 * item + size(Size::MenuSeparator);
    sh.name("menu", 8, y + 6);
    sh.part(Part::MenuPopup, [100, y, 300, y + height], State::NONE, "");
    let mut iy = y + size(Size::MenuPad);
    for (i, (label, s)) in [("Open", State::NONE), ("Save", State::SELECTED), ("Chosen", State::CHECKED), ("Disabled", State::DISABLED)].into_iter().enumerate() {
        if i == 3 {
            sh.part(Part::MenuSeparator, [100, iy, 300, iy + size(Size::MenuSeparator)], State::NONE, "");
            iy += size(Size::MenuSeparator);
        }
        sh.part(Part::MenuItem, [100, iy, 300, iy + item], s, label);
        if s == State::CHECKED {
            sh.part(Part::MenuCheck, [108, iy, 132, iy + item], s, "");
            sh.part(Part::MenuArrow, [268, iy, 292, iy + item], s, "");
        }
        iy += item;
    }
    // surfaces
    for (i, (name, part)) in [("card", Common::Card(CardKind::Filled)), ("elevated", Common::Card(CardKind::Elevated)), ("outlined", Common::Card(CardKind::Outlined)), ("dialog", Common::Dialog { foot: 0 })].into_iter().enumerate() {
        let x = 320 + i as i32 * 108;
        sh.common(part, [x, y, x + 96, y + 70], State::NONE, name);
    }
    sh.common(Common::Tooltip, [320, y + 82, 416, y + 106], State::NONE, "Tooltip");
    sh.common(Common::Snackbar, [428, y + 82, 640, y + 82 + 40], State::NONE, "Snackbar");
    sh.common(Common::Card(CardKind::Filled), [650, y + 82, 740, y + 122], State::SELECTED, "chosen");
    y += height.max(122) + 12;
    // bars and navigation
    sh.name("bars", 8, y + 6);
    sh.part(Part::Scroll { part: ScrollPart::ArrowStart, vertical: false }, [100, y, 112, y + 12], State::NONE, "");
    sh.part(Part::Scroll { part: ScrollPart::Track, vertical: false }, [112, y, 300, y + 12], State::NONE, "");
    sh.part(Part::Scroll { part: ScrollPart::Thumb, vertical: false }, [130, y, 200, y + 12], State::NONE, "");
    sh.part(Part::Scroll { part: ScrollPart::Thumb, vertical: false }, [220, y, 260, y + 12], State::HOT, "");
    sh.part(Part::Scroll { part: ScrollPart::ArrowEnd, vertical: false }, [300, y, 312, y + 12], State::NONE, "");
    sh.part(Part::SizeGrip, [320, y, 332, y + 12], State::NONE, "");
    sh.common(Common::ColumnHeader(Place::Middle), [350, y - 4, 450, y - 4 + size(Size::ColumnHeader)], State::NONE, "Name");
    sh.common(Common::ColumnHeader(Place::Middle), [450, y - 4, 550, y - 4 + size(Size::ColumnHeader)], State::HOT, "Size");
    sh.part(Part::GroupBox, [570, y - 4, 660, y + 24], State::NONE, "");
    sh.part(Part::FocusRect, [670, y - 4, 740, y + 24], State::NONE, "");
    y += size(Size::ColumnHeader) + 6;
    let rail = size(Size::RailItem);
    sh.name("rail / nav", 8, y + 6);
    for (i, s) in [State::NONE, State::HOT, State::SELECTED, State::DISABLED].into_iter().enumerate() {
        let x = 100 + i as i32 * 80;
        let part = Common::RailItem;
        sh.common(part, [x, y, x + 72, y + rail], s, "");
        sh.env.label_text(sh.t, TextRole::Small, Part::Common(part), s, "Inbox", [x, y + rail - 18, x + 72, y + rail - 2], Align::Centre);
    }
    sh.common(Common::NavigationBar, [430, y, 740, y + rail], State::NONE, "");
    for (i, s) in [State::SELECTED, State::NONE, State::HOT].into_iter().enumerate() {
        let x = 440 + i as i32 * 100;
        let part = Common::NavigationItem;
        sh.common(part, [x, y + 1, x + 90, y + rail], s, "");
        sh.env.label_text(sh.t, TextRole::Small, Part::Common(part), s, "Nav", [x, y + rail - 18, x + 90, y + rail - 2], Align::Centre);
    }
    y += rail + 8;
    sh.common(Common::ToolBar, [8, y, 372, y + 36], State::NONE, "");
    sh.common(Common::ToolGroup, [16, y + 4, 140, y + 32], State::NONE, "group");
    sh.common(Common::Breadcrumb, [150, y + 4, 364, y + 32], State::NONE, "");
    sh.common(Common::BreadcrumbSegment, [160, y + 6, 230, y + 30], State::HOT, "Home");
    sh.common(Common::NavButton, [240, y + 6, 264, y + 30], State::HOT, "<");
    sh.common(Common::StatusBar, [380, y, 560, y + size(Size::StatusBar)], State::NONE, "Ready");
    sh.common(Common::TabStrip, [568, y, 750, y + 36], State::NONE, "");
    sh.common(Common::Tab(Place::Only), [568, y, 658, y + 36], State::SELECTED, "Tab");
    sh.common(Common::Mark(Mark::Tab), [568, y, 658, y + 36], State::NONE, "");
    y += 44;
    sh.common(Common::ExpanderHeader, [8, y, 248, y + 30], State::OPEN, "Expander");
    sh.common(Common::ExpanderBody, [8, y + 30, 248, y + 60], State::NONE, "body");
    sh.common(Common::TaskPane, [256, y, 440, y + 70], State::NONE, "");
    sh.common(Common::TaskPaneHeader, [262, y + 4, 434, y + 28], State::HOT, "Header");
    sh.common(Common::TaskPaneBody, [262, y + 30, 434, y + 66], State::NONE, "body");
    sh.part(Part::MenuBar, [448, y, 750, y + size(Size::MenuBar)], State::NONE, "");
    sh.part(Part::MenuItem, [452, y + 2, 500, y + size(Size::MenuBar) - 2], State::OPEN, "File");
    sh.part(Part::MenuItem, [504, y + 2, 552, y + size(Size::MenuBar) - 2], State::HOT, "Edit");
    sh.common(Common::Divider, [448, y + 46, 750, y + 50], State::NONE, "");
    sh.part(Part::DropButton, [460, y + 54, 500, y + 70], State::NONE, "");
    sh.part(Part::DropButton, [510, y + 54, 550, y + 70], State::OPEN, "");
}

/// A window drawn as the frame widget would.
fn window(sh: &mut Sheet<'_>, r: Rect, active: bool, hot: Option<usize>, state: State) {
    let caption = sh.env.style.caption();
    let shape = Common::WindowBack { caption: caption.height, border: caption.border };
    let base = State::NONE.when(active, State::ACTIVE);
    let client = [r[0] + caption.border, r[1] + caption.border + caption.height, r[2] - caption.border, r[3] - caption.border];
    let back = sh.env.style.color(ColorRole::Window);
    sh.t.fill(client, back);
    sh.common(shape, r, base, "");
    let band = [r[0] + caption.border + 8 + caption.title_margin, r[1] + caption.border, r[0] + 260, client[1]];
    let ink = sh.env.label(Part::Common(shape), base);
    sh.env.draw_text(sh.t, TextRole::Caption, "Mail - Universal UI", band, Align::Start, ink);
    let mut x = r[2] - caption.border - caption.margin - caption.order.len() as i32 * caption.width;
    for (i, b) in caption.order.iter().enumerate() {
        let s = base.when(hot == Some(i), state);
        sh.common(Common::CaptionButton(*b, Place::of(i, caption.order.len())), [x, band[1], x + caption.width, client[1]], s, "");
        x += caption.width;
    }
    let bar = [client[0], client[1], client[2], client[1] + sh.env.style.size(Size::MenuBar)];
    sh.part(Part::MenuBar, bar, State::NONE, "");
    sh.part(Part::MenuItem, [bar[0] + 4, bar[1] + 2, bar[0] + 56, bar[3] - 3], State::NONE, "File");
    sh.common(Common::Button(ButtonKind::Filled), [client[0] + 16, bar[3] + 12, client[0] + 112, bar[3] + 12 + sh.env.style.size(Size::Button)], State::NONE, "Ok");
}

const WINDOWS: (i32, i32) = (760, 620);

fn windows(t: &mut dyn Target, theme: &Material) {
    let env = Env::new(Box::new(theme.clone()), Box::new(theme.clone()), Box::<BlockText>::default());
    let mut sh = Sheet { env, t };
    sh.t.fill([0, 0, WINDOWS.0, WINDOWS.1], 0x0080_8890);
    window(&mut sh, [8, 8, 376, 150], true, None, State::NONE);
    window(&mut sh, [384, 8, 752, 150], false, None, State::NONE);
    window(&mut sh, [8, 158, 376, 300], true, Some(0), State::HOT);
    window(&mut sh, [384, 158, 752, 300], true, Some(2), State::HOT);
    window(&mut sh, [8, 308, 376, 450], true, Some(1), State::PUSHED);
    window(&mut sh, [384, 308, 752, 450], true, Some(1), State::DISABLED);
    // the other glyphs, a modal scrim over the lower window
    let bar = theme.color(ColorRole::Window);
    sh.t.fill([8, 458, 376, 610], bar);
    for (i, b) in BUTTONS.into_iter().enumerate() {
        let x = 16 + i as i32 * 50;
        sh.part(Part::CaptionButton(b), [x, 470, x + 46, 500], State::ACTIVE, "");
    }
    window(&mut sh, [384, 458, 752, 610], false, None, State::NONE);
    sh.common(Common::Scrim, [384, 458, 752, 610], State::NONE, "");
    sh.common(Common::Dialog { foot: 0 }, [460, 490, 680, 590], State::NONE, "Delete?");
    sh.common(Common::Button(ButtonKind::Text), [580, 550, 664, 582], State::NONE, "Delete");
}

fn sheets() -> [(&'static str, Material); 3] {
    [
        ("light", Material::new(Seed::Purple, false)),
        ("dark", Material::new(Seed::Blue, true)),
        ("dense-light", Material::dense(Seed::Green, false).low_resolution_corners(true)),
    ]
}

fn painted(size: (i32, i32), f: impl FnOnce(&mut dyn Target)) -> Shot {
    shot(size.0, size.1, 0x00FF_00FF, f)
}

#[test]
fn control_sheets() {
    for (name, theme) in sheets() {
        check(DIR, &format!("controls-{name}"), &painted(sheet_size(&theme), |t| controls(t, &theme)));
    }
}

#[test]
fn window_sheets() {
    for (name, theme) in sheets() {
        check(DIR, &format!("windows-{name}"), &painted(WINDOWS, |t| windows(t, &theme)));
    }
}

#[test]
fn painting_in_tiles_equals_painting_whole() {
    for (name, theme) in sheets() {
        type Paint = fn(&mut dyn Target, &Material);
        for (size, paint) in [(sheet_size(&theme), controls as Paint), (WINDOWS, windows as Paint)] {
            assert_tiles_equal(size, (113, 97), name, |t| paint(t, &theme));
        }
    }
}

#[test]
fn edges_follow_the_measured_contract() {
    let theme = Material::new(Seed::Blue, false);
    uui_testkit::every::assert_edges(&theme);
    uui_testkit::every::assert_edge_colours(&theme);
}

#[test]
fn navigation_bar_is_the_one_of_universal_material() {
    let theme = Material::new(Seed::Blue, false);
    assert_eq!(theme.size(Size::NavigationBar), 64);
    // the pill of the chosen item, 56 by 32
    let image = painted((100, 64), |t| {
        theme.draw(t, Part::Common(Common::NavigationItem), [0, 0, 100, 64], State::SELECTED, theme.default_colors());
    });
    let inked: Vec<i32> = (0..100).filter(|x| image.at(*x, 23) != 0x00FF_00FF).collect();
    assert_eq!((inked[0], inked.len()), (22, 56));
}

#[test]
fn the_focus_ring_shows_on_every_focusable_part() {
    let focusable = [
        Common::Button(ButtonKind::Filled), Common::Button(ButtonKind::Outlined), Common::IconButton(IconButtonKind::Standard), Common::Fab,
        Common::Switch { position: 0 }, Common::Switch { position: 1000 }, Common::SliderThumb, Common::Tab(Place::Only), Common::Segment(Place::Middle),
        Common::Chip, Common::Card(CardKind::Filled), Common::ListRow, Common::SideItem, Common::RailItem, Common::CalendarDay,
        Common::Field { kind: FieldKind::Outlined, notch: None }, Common::Field { kind: FieldKind::Filled, notch: None },
        Common::ExpanderHeader, Common::TreeToggle,
    ];
    for theme in flavours() {
        for part in focusable {
            let paint = |s| {
                painted((80, 60), |t| {
                    theme.draw(t, Part::Common(part), inset([0, 0, 80, 60], 8), s, theme.default_colors());
                })
            };
            assert_ne!(paint(State::NONE), paint(State::FOCUSED), "{part:?}");
        }
    }
}

// ---------- centres ----------

/// Distance of the middle of what differs between two paintings from the middle of the part, in 1/64 of a pixel.
fn off_centre(a: &Shot, b: &Shot, (w, h): (i32, i32)) -> (i32, i32) {
    let c = weight_centre(a, b).expect("the two are the same");
    (c.0 - (2 * MARGIN + w) * 32, c.1 - (2 * MARGIN + h) * 32)
}

#[test]
fn marks_are_in_the_middle_at_every_scale() {
    for scale in SCALES {
        for step in [0, 2] {
            let theme = at_scale(Material::new(Seed::Purple, false).density(step), scale);
            let paint = |part, side, s| part_shot(&theme, part, (side, side), s, 0xFFFFFF);
            let near = |what: &str, a: &Shot, b: &Shot, side| {
                let (x, y) = off_centre(a, b, (side, side));
                assert!(x.abs() <= 2 && y.abs() <= 2, "{what} at {scale:?}: {x}, {y}");
            };
            let radio = scale.px(theme.size(Size::Radio));
            let blank = paint(common(Common::SegmentTrack), radio, State::NONE);
            for s in [State::NONE, State::HOT, State::PUSHED, State::FOCUSED, State::DISABLED] {
                let (off, on) = (paint(Part::RadioButton, radio, s), paint(Part::RadioButton, radio, s.with(State::CHECKED)));
                near("ring", &blank, &off, radio);
                near("ring and dot", &blank, &on, radio);
                let check = scale.px(theme.size(Size::Check));
                let blank = paint(common(Common::SegmentTrack), check, State::NONE);
                near("check box", &blank, &paint(Part::CheckBox, check, s), check);
                near("mixed", &blank, &paint(Part::CheckBox, check, s.with(State::MIXED)), check);
            }
            // the dot against the ring, in the same colour: the disabled one
            let (off, on) = (paint(Part::RadioButton, radio, State::DISABLED), paint(Part::RadioButton, radio, State::DISABLED.with(State::CHECKED)));
            near("dot", &off, &on, radio);
            // the pill, and the middle of the icon the component puts in it
            for (part, height) in [(Common::RailItem, Size::RailItem), (Common::NavigationItem, Size::NavigationBar)] {
                let size = (scale.px(80), scale.px(theme.size(height)));
                let s = part_shot(&theme, common(part), size, State::SELECTED, 0xFF00FF);
                let pill = extent(&s, |c| c != 0xFF00FF).unwrap();
                let (icon, line) = (scale.px(theme.size(Size::Icon)), scale.px(theme.text(TextRole::Small).line));
                let top = MARGIN + mid(0, size.1, icon + scale.px(2) + line);
                assert_eq!(pill[1] + pill[3], 2 * top + icon, "{part:?} at {scale:?}");
                assert_eq!(pill[0] + pill[2], 2 * (MARGIN + mid(0, size.0, icon)) + icon, "{part:?} at {scale:?}");
            }
        }
    }
}

#[test]
fn a_state_does_not_move_or_resize_a_mark() {
    for scale in SCALES {
        let theme = at_scale(Material::new(Seed::Purple, false), scale);
        let side = scale.px(18);
        // the box, chosen, is a solid square of its colour
        let boxes = [State::NONE, State::HOT, State::PUSHED, State::FOCUSED].map(|s| {
            let image = part_shot(&theme, Part::CheckBox, (side, side), s.with(State::CHECKED), 0xFFFFFF);
            extent(&image, |c| c == theme.color(ColorRole::Accent))
        });
        assert!(boxes.iter().all(|b| *b == boxes[0]), "{scale:?}: {boxes:?}");
        // the handle of a switch goes straight to the right, at one height
        let (w, h) = (scale.px(52), scale.px(32));
        let mut last = 0;
        for position in (50..=1000).step_by(50) {
            // the colours change on the way: the handle is what has the colour of its middle
            let image = part_shot(&theme, common(Common::Switch { position }), (w, h), State::NONE, 0x123456);
            let want = MARGIN * 2 + h + (w - h) * 2 * i32::from(position) / 1000;
            let own = image.at(want / 2, MARGIN + h / 2);
            let r = extent(&image, |c| c == own).unwrap();
            let x = r[0] + r[2];
            assert!((x - want).abs() <= 2 && (r[1] + r[3] - 2 * MARGIN - h).abs() <= 1, "{scale:?} {position}: {r:?} for {want}");
            assert!(x > last);
            last = x;
        }
    }
}

#[test]
fn slider_and_handle_have_one_middle() {
    for scale in SCALES {
        let theme = at_scale(Material::new(Seed::Purple, false), scale);
        let (w, h) = (scale.px(120), scale.px(theme.size(Size::SliderTrack)));
        for part in [Common::SliderTrack { value: 500 }, Common::SliderThumb] {
            let image = part_shot(&theme, common(part), (w, h), State::NONE, 0xFF00FF);
            let e = extent(&image, |c| c != 0xFF00FF).unwrap();
            assert_eq!(e[1] + e[3], 2 * MARGIN + h, "{part:?} at {scale:?}");
        }
    }
}

/// The slider repaints 8 pixels at each side of the handle, where it was and where it is.
#[test]
fn a_new_value_changes_the_track_only_beside_the_handle() {
    for scale in SCALES {
        for theme in flavours() {
            let theme = at_scale(theme, scale);
            let (w, h, thumb) = (scale.px(120), scale.px(theme.size(Size::SliderTrack)), scale.px(theme.size(Size::SliderThumb)));
            let paint = |value| part_shot(&theme, common(Common::SliderTrack { value }), (w, h), State::NONE, 0xFF00FF);
            let at = |value: i32| MARGIN + ((w - thumb) * value + 500) / 1000;
            for value in (0..200).chain(800..1000).step_by(7) {
                let (a, b) = (paint(value as u16), paint(value as u16 + 7));
                let (from, to) = (at(value) - scale.px(8), at(value + 7) + thumb + scale.px(8));
                for y in MARGIN..MARGIN + h {
                    for x in (MARGIN..from).chain(to..MARGIN + w) {
                        assert_eq!(a.at(x, y), b.at(x, y), "{x},{y} from {value} at {scale:?}");
                    }
                }
            }
        }
    }
}

#[test]
fn the_highlight_of_a_menu_fills_its_item() {
    for scale in SCALES {
        for theme in flavours() {
            let theme = at_scale(theme, scale);
            // the published padding of a group: what is left at each side
            assert_eq!(theme.size(Size::MenuPadX), 2);
            let (w, h) = (scale.px(160), scale.px(theme.size(Size::MenuItem)));
            let paint = |s| part_shot(&theme, Part::MenuItem, (w, h), s, 0xFFFFFF);
            let hover = extent(&paint(State::SELECTED.with(State::HOT)), |c| c != 0xFFFFFF);
            assert_eq!(hover, Some([MARGIN, MARGIN, MARGIN + w, MARGIN + h]), "{scale:?}");
        }
    }
}

/// The highlight of a row that goes under the bar is seen up to the edge.
#[test]
fn the_track_of_a_scroll_bar_lets_what_is_behind_show() {
    let track = Part::Scroll { part: ScrollPart::Track, vertical: true };
    for theme in flavours() {
        let seen = |back, colors: &[u32]| shot(12, 40, back, |t| _ = theme.draw(t, track, [0, 0, 12, 40], State::NONE, colors)).at(6, 20);
        let own = theme.default_colors().to_vec();
        assert_ne!(seen(0xFFFFFF, &own), seen(0xDDDDDD, &own));
        assert_ne!(seen(0xFFFFFF, &own), 0xFFFFFF);
        let mut given = own;
        given[0] = 0x0000_00FF; // COLOR_SCROLLBAR, red as a COLORREF
        assert_eq!(seen(0xFFFFFF, &given), 0x00FF_0000);
    }
}

// ---------- ripple ----------

const PRESSED: [(Part, (i32, i32)); 9] = [
    (Part::Common(Common::Button(ButtonKind::Filled)), (120, 40)), (Part::Common(Common::Button(ButtonKind::Text)), (90, 40)),
    (Part::Common(Common::Button(ButtonKind::Elevated)), (120, 41)), (Part::Common(Common::IconButton(IconButtonKind::Standard)), (40, 40)),
    (Part::Common(Common::ListRow), (400, 56)), (Part::MenuItem, (200, 48)), (Part::Common(Common::Chip), (70, 32)),
    (Part::Common(Common::RailItem), (80, 64)), (Part::Common(Common::Card(CardKind::Outlined)), (181, 97)),
];

fn ink_shot(theme: &Material, part: Part, (w, h): (i32, i32), inks: &[Ink], back: u32) -> Shot {
    let state = State::HOT.when(inks.iter().any(|i| i.left.is_none()), State::PUSHED);
    let moved: Vec<Ink> = inks.iter().map(|i| Ink { at: i.at.map(|(x, y)| (MARGIN + x, MARGIN + y)), ..*i }).collect();
    shot(w + 2 * MARGIN, h + 2 * MARGIN, back, |t| theme.draw_ink(t, part, [MARGIN, MARGIN, MARGIN + w, MARGIN + h], state, &moved))
}

/// How far a pixel is from another, in the component that changes most.
fn far(a: u32, b: u32) -> u32 {
    [0, 8, 16].iter().map(|s| (a >> s & 255).abs_diff(b >> s & 255)).max().unwrap()
}

#[test]
fn a_ripple_covers_its_part_keeps_to_its_shape_and_ends() {
    for scale in [SCALES[0], SCALES[1], SCALES[4]] {
        let mut theme = at_scale(Material::new(Seed::Purple, false), scale);
        // a press also changes the shape of a button; here only the ripple is looked at
        for name in ["md.comp.button.small.pressed.container.shape", "md.comp.icon-button.small.pressed.container.shape"] {
            assert!(theme.set_token(name, Value::parse("full")));
        }
        for (part, (w, h)) in PRESSED {
            let size = (scale.px(w), scale.px(h));
            let back = 0xFFFFFF;
            assert!(theme.takes_ink(part, State::PUSHED) && !theme.takes_ink(part, State::DISABLED));
            let (hover, blank) = (part_shot(&theme, part, size, State::HOT, back), part_shot(&theme, part, size, State::NONE, back));
            for at in [(0, 0), (size.0 - 1, size.1 - 1), (size.0 / 3, size.1 / 2)] {
                let (mut covered, mut held) = (0, None);
                for age in (0..=4000).step_by(100) {
                    let ink = Ink { at: Some(at), age, left: None };
                    let image = ink_shot(&theme, part, size, &[ink], back);
                    let mut now = 0;
                    for (i, (p, h)) in image.pixels.iter().zip(&hover.pixels).enumerate() {
                        // only what the hover paints too, whatever the shape
                        if p != h {
                            now += far(*p, *h);
                            assert!(blank.pixels[i] != *h || part == PRESSED[2].0, "{part:?} {at:?} {age}: painted at {i}");
                        }
                    }
                    assert!(now + now / 50 + 8 >= covered, "{part:?} {at:?} {age}: it shrank from {covered} to {now}");
                    covered = now;
                    if theme.ink_step(part, [0, 0, size.0, size.1], &ink) == InkStep::Held {
                        // nothing changes from here on
                        assert!(held.as_ref().is_none_or(|h| *h == image), "{part:?} {at:?} {age}");
                        held = Some(image);
                    } else {
                        assert!(held.is_none(), "{part:?} {at:?} {age}: it moves again");
                    }
                }
                // at the end every pixel the hover changes has the press
                let last = held.expect("it covers its part in 4 s");
                for (i, (b, h)) in blank.pixels.iter().zip(&hover.pixels).enumerate() {
                    if far(*b, *h) >= 6 {
                        assert_ne!(last.pixels[i], *h, "{part:?} {at:?}: not covered at {i}");
                    }
                }
            }
            // it fades for 750 ms from the release, however long it was held; from the keyboard, from 300 ms on
            let step = |at, age, left| theme.ink_step(part, [0, 0, size.0, size.1], &Ink { at, age, left: Some(left) });
            assert_eq!([step(Some((1, 1)), 800, 749), step(Some((1, 1)), 800, 750)], [InkStep::Moving, InkStep::Done]);
            assert_eq!([step(None, 1049, 1049), step(None, 1050, 1050)], [InkStep::Moving, InkStep::Done]);
            assert_eq!(ink_shot(&theme, part, size, &[], back), hover, "{part:?}: what is left is the hover");
            let faint = ink_shot(&theme, part, size, &[Ink { at: Some((1, 1)), age: 800, left: Some(745) }], back);
            assert!(faint.pixels.iter().zip(&hover.pixels).all(|(a, b)| far(*a, *b) <= 2), "{part:?}: it goes in a jump");
        }
    }
}

/// The edge has no line: from a pixel to the next the colour changes little.
#[test]
fn the_edge_of_a_ripple_is_soft() {
    let theme = Material::new(Seed::Purple, false);
    let image = ink_shot(&theme, common(Common::ListRow), (400, 56), &[Ink { at: Some((200, 28)), age: 300, left: None }], 0xFFFFFF);
    let y = MARGIN + 28;
    let row: Vec<u32> = (MARGIN + 60..MARGIN + 340).map(|x| image.at(x, y)).collect();
    assert!(row.windows(2).all(|w| far(w[0], w[1]) <= 8), "a jump in the edge");
    assert!(far(row[140], row[0]) >= 20, "the ripple shows");
}

/// Two presses are both there, and one is over the other.
#[test]
fn several_ripples_at_a_time() {
    let theme = Material::new(Seed::Purple, false);
    let size = (400, 56);
    let (a, b) = (Ink { at: Some((60, 28)), age: 250, left: Some(100) }, Ink { at: Some((340, 28)), age: 150, left: None });
    let of = |inks: &[Ink]| ink_shot(&theme, common(Common::ListRow), size, inks, 0xFFFFFF);
    let (one, two, both, none) = (of(&[a]), of(&[b]), of(&[a, b]), of(&[]));
    let at = |s: &Shot, x| s.at(MARGIN + x, MARGIN + 28);
    assert!(at(&both, 60) == at(&one, 60) && at(&both, 60) != at(&none, 60));
    assert!(at(&both, 340) == at(&two, 340) && at(&both, 340) != at(&none, 340));
    let twice = of(&[Ink { age: 3000, ..b }, Ink { at: Some((200, 28)), age: 3000, left: None }]);
    assert!(far(at(&twice, 200), at(&none, 200)) > far(at(&of(&[Ink { age: 3000, ..b }]), 200), at(&none, 200)), "they add up");
    // more than what is painted together
    let many: Vec<Ink> = (0..6).map(|i| Ink { at: Some((40 + i * 60, 28)), age: 60, left: None }).collect();
    assert!((0..6).all(|i| at(&of(&many), 40 + i * 60) != at(&none, 40 + i * 60)));
}

#[test]
fn a_ripple_can_be_faster_or_a_flat_layer() {
    let mut theme = Material::new(Seed::Purple, false);
    let r = [0, 0, 100, 48];
    let step = |theme: &Material, age, left| theme.ink_step(Part::MenuItem, r, &Ink { at: Some((50, 24)), age, left });
    let covers = |theme: &Material| (0..9000).step_by(10).find(|age| step(theme, *age, None) == InkStep::Held).unwrap();
    let slow = covers(&theme);
    assert!((200..1500).contains(&slow), "it covers in {slow} ms");
    assert!(theme.set_token("md.ripple.grow.duration", Some(Value::Number(540))) && theme.set_token("md.ripple.fade-out.duration", Some(Value::Number(150))));
    assert!(covers(&theme).abs_diff(slow / 2) <= 20);
    assert_eq!([step(&theme, 374, Some(149)), step(&theme, 375, Some(150))], [InkStep::Moving, InkStep::Done]);
    // no time at all is not a division by zero
    for name in ["grow", "fade-out"] {
        assert!(theme.set_token(&format!("md.ripple.{name}.duration"), Some(Value::Number(0))));
    }
    assert_eq!([step(&theme, 0, None), step(&theme, 0, Some(0))], [InkStep::Held, InkStep::Done]);
    assert!(theme.set_token("uui.effect.ripple", Some(Value::Number(0))));
    assert!(!theme.takes_ink(Part::MenuItem, State::PUSHED));
}

#[test]
fn painting_a_ripple_in_tiles_equals_painting_it_whole() {
    let theme = at_scale(Material::new(Seed::Purple, false), SCALES[1]);
    for (part, (w, h)) in PRESSED {
        for (age, left) in [(30, None), (120, None), (260, Some(100)), (400, Some(300))] {
            let inks = [Ink { at: Some((40, 30)), age, left }, Ink { at: Some((80, 40)), age: age / 2, left: None }];
            assert_tiles_equal((w + 40, h + 40), (23, 17), &format!("{part:?} at {age}"), |t| {
                theme.draw_ink(t, part, [20, 20, 20 + w, 20 + h], State::HOT, &inks);
            });
        }
    }
}

/// `cargo test --release -p uui-theme-material -- --ignored --nocapture cost`
#[test]
#[ignore = "a measurement, not a check"]
fn cost_of_hover_ripple_and_shadow() {
    let theme = Material::new(Seed::Purple, false);
    let mut pixels = vec![0xFFFFFF; 500 * 500];
    let mut time = |what: &str, f: &dyn Fn(&mut dyn Target)| {
        let mut t = uui_render_soft::Pixels::new(&mut pixels, 500, 500);
        let runs = 2000;
        let start = std::time::Instant::now();
        (0..runs).for_each(|_| f(&mut t));
        println!("{what}: {:.1} us", start.elapsed().as_secs_f64() * 1e6 / f64::from(runs));
    };
    let colors = theme.default_colors();
    for (name, part, (w, h)) in [("filled button 120x40", common(Common::Button(ButtonKind::Filled)), (120, 40)), ("menu item 280x48", Part::MenuItem, (280, 48)), ("list row 400x56", common(Common::ListRow), (400, 56))] {
        let r = [20, 20, 20 + w, 20 + h];
        time(&format!("{name}, hover"), &|t| _ = theme.draw(t, part, r, State::HOT, colors));
        for age in [60, 200, 460, 3000] {
            time(&format!("{name}, ripple at {age} ms"), &|t| theme.draw_ink(t, part, r, State::HOT, &[Ink { at: Some((30, 30)), age, left: None }]));
        }
    }
    for (name, r) in [("menu 200x300", [40, 40, 240, 340]), ("button 120x40", [40, 40, 160, 80])] {
        let part = if r[3] == 340 { Part::MenuPopup } else { common(Common::Button(ButtonKind::Elevated)) };
        time(&format!("{name} with its two shadows"), &|t| _ = theme.draw(t, part, r, State::NONE, colors));
        let mut flat = theme.clone();
        flat.set_token("uui.effect.shadow", Some(Value::Number(0)));
        time(&format!("{name} without"), &|t| _ = flat.draw(t, part, r, State::NONE, colors));
        time(&format!("{name}, the single shadow of uui-scene alone"), &|t| uui_scene::shape::shadow(t, r, 4, 8, 3, 77));
    }
}

/// The last column header has nothing to be divided from; the action of a
/// snackbar is on the reverse of the window.
#[test]
fn headers_and_the_action_of_a_snackbar() {
    for (theme, action) in [(Material::new(Seed::Purple, false), 0xD0BCFF), (Material::dense(Seed::Purple, true), 0x6750A4)] {
        assert_last_header(&theme, true);
        assert_eq!(theme.header_text(), TextRole::Strong);
        assert_eq!(theme.color(ColorRole::InverseLink), action);
        assert_eq!(theme.token("md.comp.snackbar.action.label-text.color"), Some(Value::Color(action)));
    }
}

/// The size of a button is a published one, and an app changes the one in use by either of its names.
#[test]
fn a_dense_button_is_the_xsmall_one() {
    let (small, xsmall) = ("md.comp.button.small.container.height", "md.comp.button.xsmall.container.height");
    for (mut theme, used, other) in [(Material::new(Seed::Blue, false), small, xsmall), (Material::dense(Seed::Blue, false), xsmall, small)] {
        let first = theme.size(Size::Button);
        assert!(theme.set_token(other, Some(Value::Px(50))));
        assert_eq!(theme.size(Size::Button), first, "{other} is not in use");
        assert!(theme.set_token("uui.size.button", Some(Value::Px(44))));
        assert_eq!(theme.size(Size::Button), 44);
        assert!(theme.set_token(used, Some(Value::Px(46))));
        assert_eq!(theme.size(Size::Button), 46, "the published name goes first");
        assert!(theme.set_token(used, None) && theme.set_token("uui.size.button", None));
        assert_eq!(theme.size(Size::Button), first);
    }
}

/// The measures of the ribbon and of the movable toolbars (`docs/ribbon.md` §3).
#[test]
fn measures_of_the_tools() {
    let theme = Material::new(Seed::Blue, false);
    let sizes = [Size::Tool, Size::ToolWidth, Size::ToolIcon, Size::ToolIconLarge, Size::RibbonTitle, Size::LooseTitle].map(|s| theme.size(s));
    assert_eq!(sizes, [30, 30, 18, 24, 17, 22]);
    assert_eq!(
        theme.tools(),
        uui_theme::ToolShape { tabs: uui_theme::RibbonTabs::Alone, turn: uui_theme::TabTurn { go: uui_theme::Distance::Share(1000), come: uui_theme::Distance::Share(1000), fades: false, covers: false }, bar_pad: [6, 3, 6, 3], dock_pad: [8, 2, 8, 6], bar_gap: 8, separator: [7, 26], panel_margin: [8, 4, 8, 8], loose_pad: [7, 3, 7, 7], loose_ends: 8, locked_fills: false, ..uui_theme::ToolShape::BASE }
    );
}

#[test]
fn the_tools_in_every_state() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let [light, dark] = [false, true].map(|dark| Material::new(Seed::Blue, dark));
    check(dir, "tools-light", &uui_testkit::tools::sheet(&light));
    check(dir, "tools-dark", &uui_testkit::tools::sheet(&dark));
}

/// The measures of the ribbon are tokens like the others.
#[test]
fn the_measures_of_the_tools_are_tokens() {
    let mut theme = Material::new(Seed::Blue, false);
    for size in [Size::Tool, Size::ToolIcon, Size::ToolIconLarge, Size::RibbonTitle, Size::LooseTitle] {
        assert!(theme.set_token(&Token::Size(size).name(), Some(Value::Px(41))), "{size:?}");
        assert_eq!(theme.size(size), 41, "{size:?}");
    }
    // the width follows the height
    assert_eq!(theme.size(Size::ToolWidth), 41);
}

/// The name in a tile of a gallery is paler when the gallery cannot be used, in the dark too: its page is always light.
#[test]
fn a_tile_that_cannot_be_chosen_has_a_paler_name() {
    let part = Part::Common(Common::GalleryTile);
    for dark in [false, true] {
        let theme = Material::new(Seed::default(), dark);
        let of = |state| theme.label(part, state, theme.default_colors()).color;
        assert_eq!((of(State::NONE), of(State::DISABLED)), (0x1B_1B1B, 0x8D_8D8D));
    }
}
