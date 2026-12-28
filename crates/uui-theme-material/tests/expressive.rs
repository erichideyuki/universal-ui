// SPDX-License-Identifier: MPL-2.0

//! What the update of 2025 brought to Material, and its one option: progress in waves.

use uui_testkit::every::{assert_reach, assert_tiles_equal, every_part};
use uui_testkit::marks::extent;
use uui_testkit::{Shot, check, shot};
use uui_theme::*;
use uui_theme_material::{Material, PRESETS, Seed};

const BACK: Rgb = 0x00FF_00FF;

fn expressive(density: u8) -> Material {
    Material::new(Seed::Blue, false).density(density).waves(true)
}

fn draw(theme: &Material, size: (i32, i32), part: Common, r: Rect, state: State) -> Shot {
    shot(size.0, size.1, BACK, |t| assert_eq!(theme.draw(t, Part::Common(part), r, state, theme.default_colors()), Drawn::Done))
}

/// The pixels of a colour, all of it or some.
fn common(part: Common) -> Part {
    Part::Common(part)
}

fn inked(image: &Shot) -> i32 {
    image.pixels.iter().filter(|p| **p != BACK).count() as i32
}

#[test]
fn the_presets_are_the_options_with_a_name() {
    let all = |m: &Material| -> Vec<_> { m.own_tokens().iter().map(|n| m.token(n)).chain(Token::all().map(|t| m.token(&t.name()))).collect() };
    for p in PRESETS {
        let (named, built) = (Material::preset(p.id, Seed::Red, true).unwrap(), Material::new(Seed::Red, true).density(p.density).waves(p.waves));
        assert_eq!((all(&named), named.name()), (all(&built), built.name()), "{}", p.id);
    }
    assert!(Material::preset("material-3", Seed::Red, true).is_none());
    // the option goes back, and says little: most of the theme is the same
    let (plain, other) = (Material::new(Seed::Blue, false), expressive(0));
    assert_eq!(all(&plain), all(&expressive(0).waves(false)));
    let (a, b) = (all(&plain), all(&other));
    let different = a.iter().zip(&b).filter(|(a, b)| a != b).count();
    assert!(a.len() == b.len() && different * 5 < a.len(), "{different} of {}", a.len());
}

#[test]
fn dense_keeps_the_published_small_sizes() {
    let table = [
        (Size::Button, [40, 32]), (Size::IconButton, [40, 32]), (Size::Segment, [40, 32]), (Size::MenuItem, [44, 36]), (Size::MenuPad, [2, 2]), (Size::Progress, [10, 10]),
        (Size::ProgressRing, [48, 40]), (Size::Loading, [48, 40]), (Size::Rail, [96, 80]), (Size::Row, [56, 40]), (Size::Field, [56, 48]),
    ];
    for (size, want) in table {
        assert_eq!([0, 2].map(|d| expressive(d).size(size)), want, "{size:?}");
    }
    assert_eq!([TextRole::Title, TextRole::Headline, TextRole::Body].map(|r| expressive(0).text(r).weight), [500, 500, 400]);
}

/// Parts inside of what they say, and the same in pieces, at every scale.
#[test]
fn everything_stays_in_its_place() {
    for density in [0, 2] {
        assert_reach(&mut expressive(density));
    }
    for scale in [Scale::ONE, Scale::ratio(5, 4), Scale::ratio(3, 2), Scale::ratio(3, 1)] {
        let mut theme = expressive(0);
        theme.set_scale(scale);
        for part in every_part().into_iter().filter(|p| matches!(p, Part::Common(c) if c.is_rare() && !matches!(c, Common::BaselineMenu(_) | Common::FormedButton(..) | Common::FormedIconButton(..) | Common::FormedFab(..) | Common::FabMenuClose(_) | Common::FabMenuItem(_) | Common::JoinedButton { .. } | Common::FormedChip(_) | Common::FormedRow(_) | Common::GridRow) || matches!(c, Common::ProgressBusy { .. } | Common::ProgressRingBusy { .. }))) {
            let Part::Common(common) = part else { continue };
            let bar = matches!(common, Common::ProgressWave { .. } | Common::ProgressBusy { .. });
            let (w, h) = if bar { (900, scale.px(10)) } else { (scale.px(48), scale.px(48)) };
            let r = [7, 5, 7 + w, 5 + h];
            let image = assert_tiles_equal((w + 14, h + 10), (61, 13), &format!("{common:?}"), |t| _ = theme.draw(t, part, r, State::NONE, theme.default_colors()));
            let painted = extent(&image, |c| c != 0).unwrap();
            assert!(painted[0] >= 0, "{painted:?}");
            let alone = draw(&theme, (w + 14, h + 10), common, r, State::NONE);
            let e = extent(&alone, |c| c != BACK).unwrap();
            assert!((0..2).all(|i| e[i] >= r[i] && e[i + 2] <= r[i + 2]), "{common:?} at {scale:?}: {e:?} out of {r:?}");
        }
    }
}

/// Every width of a bar, value and moment: no hole, nothing left behind, and no jump from one frame to the next.
#[test]
fn waves_and_shapes_never_jump() {
    let theme = expressive(0);
    let far = |a: &Shot, b: &Shot| a.pixels.iter().zip(&b.pixels).filter(|(a, b)| (0..3).any(|i| (**a >> (8 * i) & 0xFF).abs_diff(**b >> (8 * i) & 0xFF) > 128)).count();
    type Moment = fn(u32) -> Common;
    let moments: [(Moment, u32, (i32, i32), usize); 5] = [
        (|clock| Common::LoadingBusy { contained: false, clock }, 5000, (48, 48), 60),
        (|clock| Common::LoadingBusy { contained: true, clock }, 5000, (48, 48), 60),
        (|clock| Common::ProgressRingBusy { clock }, 7000, (48, 48), 40),
        (|clock| Common::ProgressRingWave { value: 700, swing: 1000, clock }, 3000, (48, 48), 40),
        (|clock| Common::ProgressWave { value: 700, swing: 1000, clock }, 3000, (300, 10), 60),
    ];
    for (part, end, (w, h), most) in moments {
        let mut last = draw(&theme, (w, h), part(0), [0, 0, w, h], State::NONE);
        for clock in (4..end).step_by(4) {
            let now = draw(&theme, (w, h), part(clock), [0, 0, w, h], State::NONE);
            let n = far(&now, &last);
            assert!(n <= most, "{:?}: {n} pixels", part(clock));
            last = now;
        }
    }
    // a value that grows only adds to the done part
    for swing in [0, 400, 1000] {
        for ring in [false, true] {
            let mut last = 0;
            for value in 0..=1000 {
                let part = if ring { Common::ProgressRingWave { value, swing, clock: 300 } } else { Common::ProgressWave { value, swing, clock: 300 } };
                let (w, h) = if ring { (48, 48) } else { (200, 10) };
                let image = draw(&theme, (w, h), part, [0, 0, w, h], State::NONE);
                let done = image.pixels.iter().filter(|p| **p == theme.color(ColorRole::Accent)).count() as i32;
                assert!(done + 12 >= last, "{part:?}: {done} after {last}");
                last = done;
            }
            assert!(last > 100);
        }
    }
}

#[test]
fn a_flat_wave_is_the_bar_of_the_value() {
    let theme = expressive(0);
    for value in [0, 1, 40, 500, 990, 1000] {
        let (bar, ring) = ([10, 10, 210, 20], [10, 10, 58, 58]);
        let same = |a, b, r| assert!(draw(&theme, (220, 68), a, r, State::NONE).pixels == draw(&theme, (220, 68), b, r, State::NONE).pixels, "{a:?}");
        same(Common::Progress { value }, Common::ProgressWave { value, swing: 0, clock: 777 }, bar);
        same(Common::ProgressRing { value }, Common::ProgressRingWave { value, swing: 0, clock: 777 }, ring);
    }
}

/// A value that gets to its end while the wave is still there: the ring closes, and the wave lies down after.
#[test]
fn a_full_ring_keeps_its_wave() {
    for scale in [Scale::ONE, Scale::ratio(3, 2), Scale::ratio(4, 1)] {
        let mut theme = expressive(0);
        theme.set_scale(scale);
        let (side, accent) = (scale.px(48), theme.color(ColorRole::Accent));
        let ring = |value, swing, clock| draw(&theme, (side, side), Common::ProgressRingWave { value, swing, clock }, [0, 0, side, side], State::NONE);
        let far = |a: &Shot, b: &Shot| a.pixels.iter().zip(&b.pixels).filter(|(a, b)| (**a == accent) != (**b == accent)).count();
        for clock in (0..1000).step_by(50) {
            let (before, full, round) = (ring(999, 1000, clock), ring(1000, 1000, clock), ring(1000, 0, clock));
            assert!(far(&before, &full) * 4 < far(&full, &round), "{scale:?} at {clock}: {} and {}", far(&before, &full), far(&full, &round));
            // no hole on the way around
            for turn in 0..360 {
                let ((sin, cos), half) = (f64::from(turn).to_radians().sin_cos(), f64::from(side) / 2.0);
                let hit = (0..side * 2).map(|d| f64::from(d) / 4.0).any(|d| full.at((half + d * sin) as i32, (half + d * cos) as i32) == accent);
                assert!(hit, "{scale:?} at {clock}: a hole at {turn}");
            }
        }
    }
}

/// The page says that a press can change the corners. Here only those of a toggle button change (Eric, 2026-12-26).
#[test]
fn a_press_makes_a_toggle_button_square_and_no_other() {
    let form = ButtonForm { toggle: true, ..ButtonForm::default() };
    for (density, height, plain) in [(0, 40, false), (2, 32, false), (0, 40, true), (2, 32, true)] {
        let theme = if plain { Material::new(Seed::Blue, false).density(density) } else { expressive(density) };
        // how much of the rectangle its corners leave out
        let missing = |part, state| 100 * height - inked(&draw(&theme, (100, height), part, [0, 0, 100, height], state));
        for part in [Part::PushButton, common(Common::Button(ButtonKind::Filled)), common(Common::Button(ButtonKind::Outlined)), common(Common::IconButton(IconButtonKind::Filled))] {
            let look = |s| shot(100, height, BACK, |t| _ = theme.draw(t, part, [0, 0, 100, height], s, theme.default_colors()));
            // as round as a filled one at rest
            assert_eq!(100 * height - inked(&look(State::PUSHED)), missing(Common::Button(ButtonKind::Filled), State::NONE), "{part:?}");
        }
        for part in [ButtonKind::Filled, ButtonKind::Tonal, ButtonKind::Outlined].map(|k| Common::FormedButton(k, form)).into_iter().chain([Common::FormedIconButton(IconButtonKind::Filled, form)]) {
            let [rest, on, pushed, both] = [State::NONE, State::CHECKED, State::PUSHED, State::PUSHED.with(State::CHECKED)].map(|s| missing(part, s));
            assert!(rest > on && on > pushed && pushed == both && pushed > 0, "{part:?}: {rest} {on} {pushed} {both}");
        }
        let press = Change { animation: Animation::Shape, part: Part::Common(Common::FormedButton(ButtonKind::Filled, form)), state: State::PUSHED, on: true };
        assert_eq!(theme.moves(press), Some(Move::spring(600, 800)));
    }
}

#[test]
fn a_connected_group_has_its_space_and_corners() {
    let theme = expressive(0);
    let image = shot(300, 40, BACK, |t| {
        for (i, place) in [Place::First, Place::Middle, Place::Last].into_iter().enumerate() {
            let x = 100 * i as i32;
            theme.draw(t, Part::Common(Common::Segment(place)), [x, 0, x + 100, 40], State::NONE.when(i == 1, State::SELECTED), theme.default_colors());
        }
    });
    let empty = |y: i32| (0..300).filter(|x| image.at(*x, y) == BACK).collect::<Vec<_>>();
    // two pixels between them in the middle of the height
    assert_eq!(empty(20), [99, 100, 199, 200]);
    // round at the ends; the chosen one is round on both sides, its neighbours a little
    let top = empty(0);
    assert!(top.contains(&12) && top.contains(&287) && top.contains(&113) && !top.contains(&90) && !top.contains(&209), "{top:?}");
}

fn sheet(theme: &Material, t: &mut dyn Target) {
    let s = theme.tuning().scale;
    let at = |r: Rect| r.map(|v| s.px(v));
    let mut put = |part: Common, r: Rect, state: State| _ = theme.draw(t, Part::Common(part), at(r), state, theme.default_colors());
    put(Common::Card(CardKind::Pane), [0, 0, 560, 330], State::NONE);
    // the shapes, each as it comes to rest and on the way to the next
    for i in 0..14 {
        put(Common::LoadingBusy { contained: i % 2 == 1, clock: 325 * i }, [10 + 39 * i as i32, 10, 46 + 39 * i as i32, 46], State::NONE);
    }
    for (i, value) in [0, 250, 500, 750, 1000].into_iter().enumerate() {
        let x = 10 + 110 * i as i32;
        put(Common::Loading { contained: true, value }, [x, 56, x + 48, 104], State::NONE);
        put(Common::ProgressRingWave { value, swing: 1000, clock: 0 }, [x + 54, 56, x + 102, 104], State::NONE);
        put(Common::ProgressWave { value, swing: 1000, clock: 0 }, [x, 112, x + 100, 122], State::NONE);
        put(Common::ProgressWave { value, swing: 200 * i as u16, clock: 400 }, [x, 128, x + 100, 138], State::NONE);
        put(Common::ProgressBusy { clock: 400 * i as u32 }, [x, 144, x + 100, 154], State::NONE);
        put(Common::ProgressRingBusy { clock: 1100 * i as u32 }, [x, 160, x + 40, 200], State::NONE);
        put(Common::ProgressRing { value }, [x + 54, 160, x + 94, 200], State::NONE);
    }
    let states = [State::NONE, State::HOT, State::PUSHED, State::CHECKED, State::DISABLED];
    for (i, state) in states.into_iter().enumerate() {
        let x = 10 + 110 * i as i32;
        put(Common::Button(ButtonKind::Tonal), [x, 208, x + 60, 208 + theme.size(Size::Button)], state);
        put(Common::IconButton(IconButtonKind::Filled), [x + 66, 208, x + 66 + theme.size(Size::IconButton), 208 + theme.size(Size::IconButton)], state);
        put(Common::Segment([Place::First, Place::Middle, Place::Middle, Place::Middle, Place::Last][i]), [x, 256, x + 110, 256 + theme.size(Size::Segment)], state.when(state == State::CHECKED, State::SELECTED));
        put(Common::ListRow, [x, 302, x + 104, 326], state);
    }
}

#[test]
fn the_sheets_are_the_reference() {
    for (name, dark, density, scale) in [("expressive-light", false, 0, Scale::ONE), ("expressive-dense-dark", true, 2, Scale::ratio(3, 2))] {
        let mut theme = Material::new(Seed::Purple, dark).density(density).waves(true);
        theme.set_scale(scale);
        let size = (scale.px(560), scale.px(330));
        let image = assert_tiles_equal(size, (113, 97), name, |t| sheet(&theme, t));
        check(env!("CARGO_MANIFEST_DIR"), name, &image);
    }
}

/// `cargo test --release -p uui-theme-material --test expressive -- --ignored --nocapture`
#[test]
#[ignore = "a measurement, not a check"]
fn cost_of_a_frame() {
    let (theme, plain) = (expressive(0), Material::new(Seed::Blue, false));
    type Row<'a> = (&'a str, &'a Material, fn(u32) -> Common, (i32, i32));
    let table: [Row; 8] = [
        ("loading, 48", &theme, |clock| Common::LoadingBusy { contained: false, clock }, (48, 48)),
        ("loading contained, 48", &theme, |clock| Common::LoadingBusy { contained: true, clock }, (48, 48)),
        ("wave with a value, 280", &theme, |clock| Common::ProgressWave { value: 700, swing: 1000, clock }, (280, 10)),
        ("busy waves, 280", &theme, |clock| Common::ProgressBusy { clock }, (280, 10)),
        ("busy bar of Material, 280", &plain, |clock| Common::ProgressBusy { clock }, (280, 4)),
        ("wavy ring with a value, 48", &theme, |clock| Common::ProgressRingWave { value: 700, swing: 1000, clock }, (48, 48)),
        ("busy wavy ring, 48", &theme, |clock| Common::ProgressRingBusy { clock }, (48, 48)),
        ("busy ring of Material, 40", &plain, |clock| Common::ProgressRingBusy { clock }, (40, 40)),
    ];
    for (name, theme, part, (w, h)) in table {
        let mut best = u128::MAX;
        for _ in 0..10 {
            let start = std::time::Instant::now();
            _ = shot(w, h, BACK, |t| (0..2000).for_each(|i| _ = theme.draw(t, Part::Common(part(i * 7)), [0, 0, w, h], State::NONE, theme.default_colors())));
            best = best.min(start.elapsed().as_nanos() / 2000);
        }
        println!("{name}: {}.{} us", best / 1000, best % 1000 / 100);
    }
}

/// `md.comp.button-group.*`, `md.comp.split-button.*`, `md.comp.fab.*`, `md.comp.extended-fab.*` and `md.comp.fab-menu.*` of 42.1.24.
#[test]
fn what_is_made_of_buttons_has_the_published_measures() {
    use ButtonSize::{Large, Medium, Small, XLarge, XSmall};
    let theme = Material::new(Seed::Purple, false);
    // space of a standard group; before and after the label of a split button, the mark, the space beside it
    let table = [(XSmall, 18, [12, 10], 22, 13), (Small, 12, [16, 12], 22, 13), (Medium, 8, [24, 24], 26, 15), (Large, 8, [48, 48], 38, 29), (XLarge, 8, [64, 64], 50, 43)];
    for (size, gap, lead, mark, pad) in table {
        assert_eq!(theme.group(Some(size)), GroupMeasures { gap, grow: 150 }, "{size:?}");
        let s = theme.split(Some(size));
        assert_eq!((s.lead, s.gap, s.mark, s.pad), (lead, 2, mark, pad), "{size:?}");
    }
    let fabs = [(FabSize::Regular, 56, 24, 16, 8, (16, 24, 500), 16), (FabSize::Medium, 80, 28, 26, 12, (22, 28, 400), 20), (FabSize::Large, 96, 36, 28, 16, (24, 32, 400), 28)];
    for (size, side, icon, pad, gap, text, corner) in fabs {
        let m = theme.fab(size);
        let t = theme.text(m.text);
        assert_eq!(([m.side, m.icon, m.pad, m.gap], (t.size, t.line, t.weight)), ([side, icon, pad, gap], text), "{size:?}");
        let name = match size { FabSize::Regular => "md.comp.fab.container.shape".into(), size => format!("md.comp.fab.{}.container.shape", format!("{size:?}").to_lowercase()) };
        assert_eq!(theme.token(&name), Some(Value::Px(corner)), "{name}");
    }
    let m = theme.fab_menu().unwrap();
    assert_eq!([m.close, m.close_icon, m.space, m.item, m.gap, m.pad, m.icon, m.icon_gap], [56, 20, 8, 56, 4, 24, 24, 8]);
}

/// The corners of the buttons that touch, by how much of the rectangle they leave out on each side.
#[test]
fn buttons_that_touch_have_a_corner_for_the_outside_and_one_for_the_inside() {
    let mut theme = Material::new(Seed::Purple, false);
    assert!(theme.set_token("uui.effect.shadow", Some(Value::Number(0))));
    let tokens = |size: &str, comp: &str, what: &str| match theme.token(&format!("md.comp.{comp}.{size}{what}")) { Some(Value::Px(v)) => v, other => panic!("{size} {comp} {what}: {other:?}") };
    let form = |size| ButtonForm { size: Some(size), ..ButtonForm::default() };
    for (size, name, h) in [(ButtonSize::XSmall, "xsmall", 32), (ButtonSize::Small, "small", 40), (ButtonSize::Medium, "medium", 56), (ButtonSize::Large, "large", 96), (ButtonSize::XLarge, "xlarge", 136)] {
        // how far from the corner, along the top, the first pixel is
        let start = |joint, state, r: Rect| {
            let part = Common::JoinedButton { kind: ButtonKind::Tonal, form: form(size), place: Place::Last, joint };
            let image = draw(&theme, (240, h), part, r, state);
            (r[0]..r[2]).find(|x| image.at(*x, 0) != BACK).unwrap() - r[0]
        };
        // a circle of radius r leaves its first row about this far from the corner
        let of = |radius: i32| {
            let r = f64::from(radius);
            (r - (r * r - (r - 1.0) * (r - 1.0)).sqrt()) as i32
        };
        let near = |got: i32, radius: i32, what: &str| assert!((got - of(radius)).abs() <= 2, "{name} {what}: {got}, {} for {radius}", of(radius));
        let split = |s, r| start(Joint::Split, s, r);
        let r = [0, 0, 240, h];
        near(split(State::NONE, r), tokens(name, "split-button", ".inner-corner.corner-size"), "split");
        near(split(State::HOT, r), tokens(name, "split-button", ".inner-corner.hovered.corner-size"), "split, hovered");
        near(split(State::PUSHED, r), tokens(name, "split-button", ".inner-corner.pressed.corner-size"), "split, pressed");
        near(split(State::OPEN, r), h / 2, "split, open");
        // the space of a group is inside its rectangle
        let group = |s| start(Joint::Group, s, r) - 1;
        near(group(State::NONE), tokens(name, "button-group.connected", ".inner-corner.corner-size"), "group");
        near(group(State::PUSHED), tokens(name, "button-group.connected", ".pressed.inner-corner.corner-size"), "group, pressed");
        near(group(State::SELECTED), h / 2, "group, chosen");
    }
}

/// `md.comp.chips.*` and `md.comp.list.*` of 42.1.24.
#[test]
fn chips_and_rows_have_the_published_measures() {
    let theme = Material::new(Seed::Purple, false);
    let c = theme.chip();
    assert_eq!([c.height, c.pad, c.pad_input, c.pad_icon, c.pad_picture, c.gap, c.icon, c.picture], [32, 16, 12, 8, 4, 4, 18, 24]);
    assert_eq!(theme.row(), RowMeasures { icon: 20, picture: 40, gap: 12, apart: Some(2), line: Some(16) });
    let text = |role| { let t = theme.text(role); (t.size, t.line, t.weight) };
    let roles = [TextRole::Chip, TextRole::Row, TextRole::RowStrong, TextRole::RowDetail, TextRole::RowNote];
    assert_eq!(roles.map(text), [(14, 20, 500), (16, 24, 400), (16, 24, 500), (14, 20, 400), (11, 16, 500)]);
}

/// Colour and opacity of each state of a chip and of a row, and their corners.
#[test]
fn chips_and_rows_follow_their_tokens() {
    let over = |under: u32, ink: u32, share: u8| uui_scene::shape::mix(under, ink, share);
    let near = |a: u32, b: u32| (0..3).all(|i| (a >> (8 * i) & 0xFF).abs_diff(b >> (8 * i) & 0xFF) <= 1);
    let (hover, press, faint) = (20, 26, 97);
    for dark in [false, true] {
        let theme = Material::new(Seed::Purple, dark);
        let color = |name: &str| match theme.token(&format!("md.sys.color.{name}")) { Some(Value::Color(c)) => c, other => panic!("{name}: {other:?}") };
        let (surface, on) = (color("surface"), color("on-surface"));
        let shot_of = |part: Common, s: State| shot(100, 32, surface, |t| _ = theme.draw(t, Part::Common(part), [0, 0, 100, 32], s, theme.default_colors()));
        let at = |part, s| shot_of(part, s).at(50, 16);
        let ink = |part, s| rgb(theme.label(Part::Common(part), s, theme.default_colors()).color);
        let filter = Common::FormedChip(ChipForm { toggle: true, ..ChipForm::default() });
        let raised = Common::FormedChip(ChipForm { toggle: true, elevated: true, person: false });
        let row = |segmented| Common::FormedRow(RowForm { place: Place::Middle, segmented });
        // part and state, container, content, and the colour of the layer
        let table = [
            (Common::Chip, State::NONE, "surface", "on-surface-variant", "on-surface-variant"), (filter, State::CHECKED, "secondary-container", "on-secondary-container", "on-secondary-container"),
            (raised, State::NONE, "surface-container-low", "on-surface-variant", "on-surface-variant"), (raised, State::CHECKED, "secondary-container", "on-secondary-container", "on-secondary-container"),
            (Common::ListRow, State::NONE, "surface", "on-surface", "on-surface"), (Common::ListRow, State::SELECTED, "secondary-container", "on-secondary-container", "on-surface"),
            (row(true), State::NONE, "surface", "on-surface", "on-surface"),
        ];
        for (part, s, face, content, layer) in table {
            let (face, what) = (color(face), format!("{part:?} {s:?} dark={dark}"));
            assert!(near(at(part, s), face), "{what}");
            assert_eq!(ink(part, s), color(content), "{what}");
            for (state, share) in [(State::HOT, hover), (State::FOCUSED, press), (State::HOT.with(State::PUSHED), press)] {
                assert!(near(at(part, s.with(state)), over(face, color(layer), share)), "{what} {state:?}");
            }
        }
        // disabled: 10 % for a chip that has a container; 10 % for a row, over 38 % when it is chosen
        let off = State::DISABLED;
        assert!(near(at(Common::Chip, off), surface));
        assert!(near(at(filter, off.with(State::CHECKED)), over(surface, on, press)));
        let rest = over(surface, on, press);
        let chosen = over(over(surface, on, faint), on, press);
        assert!(near(at(Common::ListRow, off), rest) && near(at(Common::ListRow, off.with(State::SELECTED)), chosen));
        assert!(near(ink(Common::ListRow, off), over(rest, on, faint)) && near(ink(Common::ListRow, off.with(State::SELECTED)), over(chosen, on, faint)));
        let mut flat = Material::new(Seed::Purple, dark);
        assert!(flat.set_token("uui.effect.shadow", Some(Value::Number(0))));
        let shot_of = |part: Common, s: State| shot(100, 32, surface, |t| _ = flat.draw(t, Part::Common(part), [0, 0, 100, 32], s, flat.default_colors()));
        // corners: how far from the side the container starts in the first line
        let start = |part, s| { let i = shot_of(part, s); (0..50).find(|x| i.at(*x, 0) != surface).unwrap_or(50) };
        let [rest, chosen, pressed] = [State::NONE, State::CHECKED, State::CHECKED.with(State::PUSHED)].map(|s| start(raised, s));
        assert!(chosen > rest && rest > pressed, "{chosen} {rest} {pressed}");
        assert_eq!(start(Common::FormedChip(ChipForm { person: true, ..ChipForm::default() }), State::CHECKED), chosen);
    }
}

/// The corners of the list are those of its first and its last row, and 4 inside.
#[test]
fn the_ends_of_a_list_are_round() {
    let mut theme = Material::new(Seed::Purple, false);
    assert!(theme.set_token("md.comp.list.list-item.segmented.container.color", Some(Value::Color(0))));
    let start = |place, foot: bool| {
        let i = draw(&theme, (100, 56), Common::FormedRow(RowForm { place, segmented: true }), [0, 0, 100, 56], State::NONE);
        (0..50).find(|x| i.at(*x, if foot { 55 } else { 0 }) != BACK).unwrap()
    };
    let (small, large) = (start(Place::Middle, false), start(Place::First, false));
    assert!(small < 4 && large > 6, "{small} {large}");
    assert_eq!([Place::First, Place::Middle, Place::Last, Place::Only].map(|p| (start(p, false), start(p, true))), [(large, small), (small, small), (small, large), (large, large)]);
}

/// The chosen button of a square group is round on both sides wherever it is, as in the page, and the others are square on both.
#[test]
fn a_chosen_button_of_a_square_group_is_whole() {
    let theme = expressive(0);
    let form = ButtonForm { size: Some(ButtonSize::Medium), square: true, toggle: true };
    for place in [Place::First, Place::Middle, Place::Last] {
        for (state, round) in [(State::NONE, false), (State::SELECTED, true), (State::SELECTED.with(State::PUSHED), false)] {
            let part = Common::JoinedButton { kind: ButtonKind::Tonal, form, place, joint: Joint::Group };
            let image = draw(&theme, (100, 56), part, [0, 0, 100, 56], state);
            // on the first line, how far the face is from each side
            let (from, to) = ((0..100).find(|x| image.at(*x, 0) != BACK).unwrap(), (0..100).rfind(|x| image.at(*x, 0) != BACK).unwrap());
            for d in [from, 99 - to] {
                assert_eq!(d > 14, round, "{place:?} {state:?}: {from}..{to}");
            }
        }
    }
}
