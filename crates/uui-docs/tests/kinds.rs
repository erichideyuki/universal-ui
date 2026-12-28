// SPDX-License-Identifier: MPL-2.0

//! The parts whose look we decided for every theme together, one theme under the other: the kinds of button, the switch, the
//! chips and the items of the navigation. A block has the colour of the label and another that of the icon.

use uui_core::{ButtonKind, ColorRole, Common, Env, Flex, IconButtonKind, Part, Rect, ScreenColors, Size, State, Style, Ui, nearest};
use uui_docs::{Choice, THEMES, make};
use uui_grid::{CellValue, Grid, GridColumn};
use uui_scene::Target;
use uui_testkit::{check, shot, shot_ui};
use uui_text_web::WebText;

const WIDTH: i32 = 1120;

fn draw(style: &dyn Style, t: &mut dyn Target, part: Common, r: Rect, s: State) {
    let own = Part::Common(part);
    let (own, s) = if style.draws(part) { (own, s) } else { nearest(own, s).unwrap() };
    style.draw(t, own, r, s, style.default_colors());
    let bgr = style.label(own, s, style.default_colors()).color;
    let (x, y) = ((r[0] + r[2]) / 2, (r[1] + r[3]) / 2);
    if !matches!(part, Common::Switch { .. } | Common::SideBar) {
        t.fill([x - 9, y - 2, x + 9, y + 2], (bgr & 0xFF) << 16 | bgr & 0xFF00 | bgr >> 16 & 0xFF);
    }
    if matches!(part, Common::SideItem | Common::RailItem) {
        let marked = s.with(State::ACTIVE);
        let ink = style.side_icon(part, marked).unwrap_or((bgr & 0xFF) << 16 | bgr & 0xFF00 | bgr >> 16 & 0xFF);
        t.fill([x - 22, y - 4, x - 12, y + 4], ink);
    }
}

fn sheet(themes: &[usize], dark: bool, colors: ScreenColors) -> uui_testkit::Shot {
    let high = 150;
    shot(WIDTH, high * themes.len() as i32, 0x0080_8080, |t| {
        for (at, n) in themes.iter().enumerate() {
            let (mut style, _) = make(&Choice { style: *n, frame: *n, dark, ..Choice::default() });
            style.set_screen(colors);
            let (style, y0) = (&*style, at as i32 * high);
            let view = style.color(uui_core::ColorRole::View);
            t.fill([0, y0, WIDTH, y0 + high - 2], view);
            for (row, s) in [State::NONE, State::HOT, State::PUSHED.with(State::HOT)].into_iter().enumerate() {
                let (mut x, y) = (6, y0 + 4 + row as i32 * 48);
                let kinds = [ButtonKind::Standard, ButtonKind::Elevated, ButtonKind::Filled, ButtonKind::Tonal, ButtonKind::Outlined, ButtonKind::Text];
                for kind in kinds {
                    draw(style, t, Common::Button(kind), [x, y, x + 66, y + style.size(Size::Button).min(44)], s);
                    x += 74;
                }
                for kind in [IconButtonKind::Filled, IconButtonKind::Tonal, IconButtonKind::Outlined, IconButtonKind::Standard] {
                    let side = style.size(Size::IconButton).min(44);
                    draw(style, t, Common::IconButton(kind), [x, y, x + side, y + side], s);
                    x += 48;
                }
                let (w, h) = (style.size(Size::SwitchWidth), style.size(Size::SwitchHeight));
                draw(style, t, Common::Switch { position: 0 }, [x, y, x + w, y + h], s);
                draw(style, t, Common::Switch { position: 1000 }, [x + 58, y, x + 58 + w, y + h], s);
                x += 120;
                for on in [State::NONE, State::CHECKED] {
                    draw(style, t, Common::Chip, [x, y, x + 48, y + style.size(Size::Chip).min(44)], s.with(on));
                    x += 54;
                }
            }
            let bar = [WIDTH - 200, y0, WIDTH, y0 + high - 2];
            draw(style, t, Common::SideBar, bar, State::NONE);
            for (i, s) in [State::NONE, State::HOT, State::SELECTED].into_iter().enumerate() {
                let y = y0 + 4 + i as i32 * 48;
                draw(style, t, Common::SideItem, [bar[0] + 6, y, bar[0] + 100, y + style.size(Size::SideItem).min(44)], s);
                draw(style, t, Common::RailItem, [bar[0] + 110, y, bar[2] - 10, y + style.size(Size::RailItem).min(46)], s);
            }
        }
    })
}

#[test]
fn the_kinds_in_every_theme() {
    let all: Vec<usize> = (0..THEMES.len()).collect();
    check(env!("CARGO_MANIFEST_DIR"), "kinds-light", &sheet(&all, false, ScreenColors::Many));
    check(env!("CARGO_MANIFEST_DIR"), "kinds-dark", &sheet(&all, true, ScreenColors::Many));
}

/// The twenty colours that Windows keeps on a screen of 256, the sixteen of a screen of 4 bits first.
const STATIC: [u32; 20] = [
    0x000000, 0x800000, 0x008000, 0x808000, 0x000080, 0x800080, 0x008080, 0xC0C0C0, 0x808080, 0xFF0000, 0x00FF00, 0xFFFF00, 0x0000FF, 0xFF00FF,
    0x00FFFF, 0xFFFFFF, 0xC0DCC0, 0xA6CAF0, 0xFFFBF0, 0xA0A0A4,
];

/// In 3.11 and 9x nothing is painted that a screen of few colours does not have: neither the system nor the host has to look for the nearest.
#[test]
fn the_old_themes_have_colours_for_old_screens() {
    let old: Vec<usize> = (0..THEMES.len()).filter(|n| ["w9x", "w311"].contains(&THEMES[*n].id)).collect();
    for (colors, name, there) in [(ScreenColors::C256, "kinds-256", 20), (ScreenColors::C16, "kinds-16", 16)] {
        let image = sheet(&old, false, colors);
        let own = if colors == ScreenColors::C256 { make(&Choice { style: old[0], ..Choice::default() }).0.palette() } else { &[] };
        let mut others: Vec<u32> = image.pixels.iter().copied().filter(|c| !STATIC[..there].contains(c) && !own.contains(c)).collect();
        others.sort_unstable();
        others.dedup();
        assert!(others.is_empty(), "{name}: {others:06X?}");
        check(env!("CARGO_MANIFEST_DIR"), name, &image);
    }
}

/// The rows of a striped grid paint the background themselves: it is the same as the one they leave to the frame, but for
/// every other row.
#[test]
fn stripes_change_only_every_other_row() {
    let size = (300, 260);
    for (n, theme) in THEMES.iter().enumerate() {
        for (dark, count) in [(false, 40), (true, 40), (false, 3), (false, 0)] {
            let paint = |stripes: bool| {
                let (style, frame) = make(&Choice { style: n, frame: n, dark, ..Choice::default() });
                let mut ui = Ui::new(Env::new(style, frame, Box::<WebText>::default()), Flex::column());
                let rows = (0..count).map(|i| vec![CellValue::from(i)]).collect::<Vec<_>>();
                let one = ui.add(ui.root(), Grid::new(vec![GridColumn::new("Number").width(120)], rows).stripes(stripes));
                ui.set_grow(one, 1);
                let shown = shot_ui(&mut ui, size);
                let (view, stripe) = (ui.env.style.color(ColorRole::View), ui.env.style.stripe());
                (shown, view, stripe)
            };
            let ((with, view, stripe), (without, ..)) = (paint(true), paint(false));
            for (a, b) in with.pixels.iter().zip(&without.pixels).filter(|(a, b)| a != b) {
                // the letters on a stripe have edges of their own
                let known = Some(*a) != stripe || *b == view;
                assert!(known && stripe.is_some(), "{} dark {dark}, {count} rows: {a:06X} for {b:06X}", theme.id);
            }
            let striped = with.pixels.iter().filter(|p| Some(**p) == stripe).count();
            assert_eq!(striped > 1000, stripe.is_some() && count > 1, "{} dark {dark}, {count} rows: {striped}", theme.id);
        }
    }
}

/// The rows and the headers of a grid touch: one at rest has no outline of its own, in any theme.
#[test]
fn rows_and_headers_of_a_grid_have_no_outline() {
    use uui_core::Place;
    let (w, h) = (80, 40);
    for (n, theme) in THEMES.iter().enumerate() {
        for dark in [false, true] {
            let (style, _) = make(&Choice { style: n, frame: n, dark, ..Choice::default() });
            for part in [Common::GridRow, Common::GridHeader(Place::Middle)] {
                let shown = shot(w, h, style.color(ColorRole::View), |t| draw(&*style, t, part, [0, 0, w, h], State::default()));
                let at = |x: i32, y: i32| shown.pixels[(y * w + x) as usize];
                // the line on the right of a header parts the columns, and the one below it the rows
                for y in 1..h - 3 {
                    assert_eq!(at(0, y), at(w / 4, y), "{} dark {dark}: {part:?} has a line on its left, at {y}", theme.id);
                }
                for x in 1..w - 3 {
                    assert_eq!(at(x, 0), at(w / 4, 0), "{} dark {dark}: {part:?} has a round corner, at {x}", theme.id);
                }
            }
        }
    }
}

/// In Material a row of the grid is square in every state, from side to side.
#[test]
fn a_row_of_a_grid_is_square_in_material() {
    let (w, h) = (80, 52);
    for (n, theme) in THEMES.iter().enumerate().filter(|(_, t)| t.id.starts_with("material")) {
        let (style, _) = make(&Choice { style: n, frame: n, ..Choice::default() });
        for state in [State::SELECTED, State::HOT, State::PUSHED, State::SELECTED.with(State::HOT)] {
            let corner = |part| {
                let shown = shot(w, h, style.color(ColorRole::View), |t| draw(&*style, t, part, [0, 0, w, h], state));
                (shown.pixels[0], shown.pixels[(h / 2 * w) as usize])
            };
            let (at, side) = corner(Common::GridRow);
            assert_eq!(at, side, "{}: {state:?}", theme.id);
            assert_ne!(side, style.color(ColorRole::View), "{}: {state:?}", theme.id);
        }
    }
}

/// A filled card is told by its colour in every theme, on the window and on the contents.
#[test]
fn a_filled_card_has_a_colour() {
    use uui_core::CardKind;
    for (n, theme) in THEMES.iter().enumerate() {
        for dark in [false, true] {
            let (style, _) = make(&Choice { style: n, frame: n, dark, ..Choice::default() });
            let middle = |kind| {
                let shown = shot(80, 60, style.color(ColorRole::View), |t| _ = style.draw(t, Part::Common(Common::Card(kind)), [0, 0, 80, 60], State::NONE, style.default_colors()));
                shown.pixels[30 * 80 + 40]
            };
            let filled = middle(CardKind::Filled);
            for (what, other) in [("window", style.color(ColorRole::Window)), ("contents", style.color(ColorRole::View)), ("outlined", middle(CardKind::Outlined))] {
                let far: u32 = (0..3).map(|i| (filled >> (8 * i) & 0xFF).abs_diff(other >> (8 * i) & 0xFF)).sum();
                assert!(far >= 18, "{} dark {dark}: {filled:06X} is hardly another than the {what}, {other:06X}", theme.id);
            }
        }
    }
}
