// SPDX-License-Identifier: MPL-2.0

//! A window from right to left in every theme: its frame, the components of navigation, and
//! every part the themes draw, which are checked here because all of them are at hand.

#[path = "../../uui-controls/tests/walk/mod.rs"]
mod walk;

use uui_controls::{Button, Icon, Label, LoadingIndicator, Progress};
use uui_core::*;
use uui_navigation::*;
use uui_overlays::MenuEntry;
use uui_testkit::every::{BACK, every_part};
use uui_testkit::{Plain, Shot, Twins, press, shot, ui};
use uui_theme_era::{Classic, Glass, SevenLike, XpLike};
use uui_theme_ios::Ios;
use uui_theme_macos::Macos;
use uui_theme_material::{Material, PRESETS, Seed};
use uui_theme_winui::WinUi;

const THEMES: [&str; 11] = ["w311", "w9x", "w10", "xp", "xp-era", "7", "7-plain", "macos", "ios", "winui", "material"];

fn theme(name: &str) -> Box<dyn Style> {
    match name {
        "w311" => Box::new(Classic::w311()),
        "w9x" => Box::new(Classic::w9x()),
        "w10" => Box::new(Classic::w10()),
        "xp" => Box::new(XpLike::modern()),
        "xp-era" => Box::new(XpLike::era()),
        "7" => Box::new(SevenLike::new(Glass::Translucent)),
        "7-plain" => Box::new(SevenLike::new(Glass::Plain)),
        "macos" => Box::new(Macos::new(false, Macos::ACCENT)),
        "ios" => Box::new(Ios::new(false, uui_theme_ios::ACCENTS[0].1.light.rgb())),
        "winui" => Box::new(WinUi::new(false, uui_theme_winui::ACCENT)),
        preset => Box::new(Material::preset(PRESETS.iter().find(|p| p.id == preset).map_or(PRESETS[0].id, |p| p.id), Seed::ALL[0], false).unwrap()),
    }
}

/// All of them, with the other presets of Material.
fn themes() -> impl Iterator<Item = (&'static str, Box<dyn Style>)> {
    THEMES.into_iter().chain(PRESETS.iter().skip(1).map(|p| p.id)).map(|name| (name, theme(name)))
}

/// The first pixel inside `r`, and out of it when not `inside`, where the two differ by more than `most` in a channel.
fn differs(a: &Shot, b: &Shot, r: Rect, inside: bool, most: u32) -> Option<(i32, i32, Rgb, Rgb)> {
    let far = |a: Rgb, b: Rgb| [0, 8, 16].iter().any(|s| (a >> s & 255).abs_diff(b >> s & 255) > most);
    let all = (0..a.height).flat_map(|y| (0..a.width).map(move |x| (x, y)));
    all.filter(|&(x, y)| shape::contains(r, x, y) == inside).map(|(x, y)| (x, y, a.at(x, y), b.at(x, y))).find(|p| far(p.2, p.3))
}

/// Ticks and question marks are only moved; all else is turned over, light and all.
#[test]
fn every_part_in_every_state() {
    let states = [
        State::ACTIVE, State::NONE, State::HOT, State::PUSHED, State::FOCUSED, State::SELECTED, State::CHECKED, State::MIXED, State::DEFAULT, State::OPEN,
        State::ERROR, State::DISABLED, State::CHECKED.with(State::DISABLED), State::ACTIVE.with(State::HOT),
    ];
    for (name, mut style) in themes() {
        let (mut marks, mut arrows) = (0, 0);
        for scale in [Scale::ONE, Scale::ratio(3, 2), Scale::ratio(7, 4)] {
            style.set_scale(scale);
            for part in every_part().into_iter().filter(|p| !matches!(p, Part::Common(c) if !style.draws(*c))) {
                let help = matches!(part, Part::CaptionButton(CaptionButton::Help) | Part::Common(Common::CaptionButton(CaptionButton::Help, _)));
                let side = scale.px(style.size(Size::Check));
                let (pad, w, h) = match part {
                    Part::CheckBox => (scale.px(12), side, side),
                    _ => (scale.px(12), scale.px(47), scale.px(30)),
                };
                let r = [pad, pad, pad + w, pad + h];
                let (room, high) = (w + 2 * pad, h + 2 * pad);
                for state in states {
                    let one = shot(room, high, BACK, |t| _ = style.draw(t, part, r, state, style.default_colors()));
                    let other = shot(room, high, BACK, |t| _ = style.draw(&mut Mirror { target: t, sum: room }, part, r, state, style.default_colors()));
                    let turned = one.turned();
                    let what = format!("{name} {part:?} {state:?} {scale:?}");
                    let tick = matches!(part, Part::MenuCheck | Part::Common(Common::BaselineMenu(MenuPart::Check))) || part == Part::CheckBox && state.has(State::CHECKED);
                    if tick || help {
                        // the mark alone: around it is a border, which may be a bevel
                        let d = scale.px(2);
                        let inner = if help { shape::square(r, scale.px(14)) } else { shape::inset(r, d) };
                        // a pressed label, and what is beside a line, is off the middle, to the other side; and so is the light copy of
                        // a disabled one in 9x, which makes it another picture
                        let off = if help { scale.px(3) } else { 0 };
                        let moved = (-off..=off).any(|dx| {
                            let one = shot(room, high, BACK, |t| _ = style.draw(&mut Offset { target: t, x: -dx, y: 0 }, part, r, state, style.default_colors()));
                            differs(&other, &one, inner, true, if help { 64 } else { 0 }).is_none()
                        });
                        assert!(moved || help && name == "w9x" && state.has(State::DISABLED), "{what}: it was to be moved");
                        assert_eq!(differs(&other, &turned, inner, false, 64), None, "{what}: around the mark");
                        marks += i32::from(differs(&one, &turned, inner, true, 64).is_some());
                    } else {
                        assert_eq!(differs(&other, &turned, [0; 4], false, 64), None, "{what}: it was to be turned over");
                        arrows += i32::from(part == Part::MenuArrow && one != turned);
                    }
                }
            }
        }
        assert!(marks > 40 && arrows > 20, "{name}: {marks} and {arrows}");
    }
}

/// Rings go clockwise and are not touched by the direction; a bar grows from the start.
#[test]
fn rings_are_upright_in_every_theme() {
    for (name, _) in themes() {
        let of = |build: &dyn Fn(&mut Ui)| {
            [Direction::Ltr, Direction::Rtl].map(|d| {
                let mut ui = ui(theme(name), theme(name), (90, 90), Flex::column().align(Align::Centre));
                ui.set_direction(d);
                build(&mut ui);
                ui.tick(1000);
                ui.tick(1240);
                shot(90, 90, BACK, |t| ui.paint(t))
            })
        };
        let ring = |ring: Progress| move |ui: &mut Ui| _ = ui.add(ui.root(), ring.clone().length(48));
        if theme(name).draws(Common::ProgressRing { value: 0 }) {
            let [one, other] = of(&ring(Progress::ring("a").value(300)));
            assert!(one == other && one != one.turned(), "{name}");
            let [one, other] = of(&ring(Progress::ring("a").busy()));
            assert!(one == other, "{name}, busy");
            let [one, other] = of(&|ui| _ = ui.add(ui.root(), LoadingIndicator::new("a")));
            assert!(one == other, "{name}, loading");
        }
        let [one, other] = of(&ring(Progress::bar("a").value(300)));
        assert!(differs(&other, &one.turned(), [0; 4], false, 64).is_none() && one != one.turned(), "{name}, bar");
    }
}

const SIZE: (i32, i32) = (360, 200);

/// The window of a theme: its title bar and buttons, all of them that it can have.
fn window(name: &str, bar: TitleBar, scale: Scale) -> Ui {
    let mut ui = ui(theme("w9x"), theme(name), SIZE, WindowFrame::new("Title \u{5D0}\u{5D1} (12)").title_bar(bar));
    ui.set_scale(scale);
    if bar == TitleBar::Unified {
        ui.add(ui.root(), Scaffold::new());
    } else {
        ui.add(ui.root(), Button::new("Body"));
    }
    ui
}

#[test]
fn every_frame_answers_where_it_is_painted() {
    for (name, _) in themes() {
        for (bar, scale, maximized) in [
            (TitleBar::Separate, Scale::ONE, false), (TitleBar::Separate, Scale::ratio(5, 4), false), (TitleBar::Separate, Scale::ONE, true),
            (TitleBar::Unified, Scale::ONE, false), (TitleBar::Unified, Scale::ratio(3, 2), false),
        ] {
            let what = format!("{name} {bar:?} {scale:?} {maximized}");
            let mut twins = Twins::new(SIZE, || window(name, bar, scale));
            twins.each(|ui| {
                let root = ui.root();
                ui.get_mut::<WindowFrame>(root).unwrap().set_maximized(maximized);
                ui.layout();
            });
            twins.check(&what);
            let hit = |ui: &Ui, x, y| ui.get::<WindowFrame>(ui.root()).unwrap().hit_test(&ui.env, ui.rect(ui.root()), x, y);
            let mut seen = Vec::new();
            for y in (0..SIZE.1).filter(|y| *y < 70 || *y > SIZE.1 - 12) {
                for x in 0..SIZE.0 {
                    let (one, other) = twins.at(x, |ui, x| hit(ui, x, y));
                    let turned = if let Hit::Resize(h, v) = other { Hit::Resize(-h, v) } else { other };
                    assert_eq!(one, turned, "{what} at {x}, {y}");
                    if !seen.contains(&one) {
                        seen.push(one);
                    }
                }
            }
            assert!(seen.iter().filter(|h| matches!(h, Hit::Button(_))).count() > 2, "{what}: {seen:?}");
            // the button that is told is the one there: with the pointer on it, it does its command
            let boxes = twins.rtl.access();
            for b in boxes.iter().filter(|n| n.id == twins.rtl.root() && n.item.is_some()) {
                let (x, y) = ((b.rect[0] + b.rect[2]) / 2, (b.rect[1] + b.rect[3]) / 2);
                assert!(matches!(hit(&twins.rtl, x, y), Hit::Button(_)), "{what} {}", b.access.name);
            }
            // a double click along the title
            for x in 0..SIZE.0 {
                let y = twins.ltr.env.caption().border.max(4) + 6;
                let (one, other) = twins.at(x, |ui, x| {
                    ui.pointer_down(x, y, 2, uui_core::Button::Main, Mods::default());
                    ui.pointer_up(x, y);
                    std::iter::from_fn(|| ui.poll()).map(|e| e.action).collect::<Vec<_>>()
                });
                assert_eq!(one, other, "{what} at {x}");
                if one.contains(&Action::Dismiss) {
                    break;
                }
            }
            twins.each(|ui| while ui.layer_count() > 0 && press(ui, Key::Escape) {});
            twins.check(&what);
        }
    }
}

/// On which side the close button is, by theme: the other one from right to left.
#[test]
fn the_buttons_go_to_the_other_side() {
    for (name, style) in themes() {
        let mut twins = Twins::new(SIZE, || window(name, TitleBar::Separate, Scale::ONE));
        let (one, other) = twins.each(|ui| {
            let close = ui.env.words.close.to_string();
            ui.access().iter().find(|n| n.access.name == close).map(|n| n.rect[0] + n.rect[2] > SIZE.0)
        });
        let right = style.caption().side == Side::Right;
        assert!(one.is_none_or(|r| r == right) && other.is_none_or(|r| r != right), "{name}");
    }
}

fn app() -> Ui {
    let mut ui = ui(Box::new(Plain::default()), Box::new(Plain::default()), (640, 420), WindowFrame::new("App"));
    let icons = [Icon::Inbox, Icon::Reply, Icon::Star];
    let items = || icons.into_iter().enumerate().map(|(i, icon)| NavItem::new(icon, &format!("Item {i}")).badge("3").level((i % 2) as u8)).collect::<Vec<_>>();
    let scaffold = ui.add(ui.root(), Scaffold::new().pane(PaneDecl::default()).appbar(BarDecl::default()));
    let entries = || vec![MenuEntry::new(1, "Open"), MenuEntry::new(2, "Recent").submenu(vec![MenuEntry::new(3, "a.txt")])];
    Scaffold::set_menu_bar(&mut ui, scaffold, MenuBar::new(vec![Menu::new("File", entries()), Menu::new("Edit", entries())]));
    Scaffold::set_rail(&mut ui, scaffold, SideBar::new("Places", items()).selected(1));
    let pane = Scaffold::set_pane(&mut ui, scaffold, 0, Flex::column().gap(6).align(Align::Stretch));
    let button = |n, name| ToolItem::new(n, Icon::ALL[n as usize * 5], name);
    ui.add(pane, ToolBar::new("Edit", (1..12).map(|n| button(n, "Tool").text()).collect()));
    ui.add(pane, Breadcrumb::new("Path", &["Disk", "Folder", "\u{5D0}\u{5D1}"]));
    let tabs = ui.add(pane, Tabs::new(&["General", "View", "\u{5D0}\u{5D1} (1)"]));
    Tabs::add_panel(&mut ui, tabs, Label::new("Inside"));
    ui.add(pane, TaskPane::new("Tasks", vec![TaskGroup::new("Files", vec![TaskItem::new(7, "Copy").icon(Icon::Copy)])]));
    ui.add(pane, NavigationBar::new("Bar", items()));
    ui.add(pane, StatusBar::new("Ready").field("12", Some(60)).grip());
    ui
}

#[test]
fn turned_over_twice_they_are_the_same() {
    walk::walk("navigation", (640, 420), 250, app, |_| {});
}
