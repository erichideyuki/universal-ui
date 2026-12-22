// SPDX-License-Identifier: MPL-2.0

//! Contract of the tables, rules of painting and the reference sheets.

use uui_core::{Align, Env};
use uui_scene::shape::inset;
use uui_testkit::{BlockText, Shot, check, shot};
use uui_theme::*;
use uui_theme_material::{Flavour, Material, SCHEMES, Seed};

use uui_testkit::every::{BUTTONS, assert_tiles_equal, every_part};

const FLAVOURS: [Flavour; 3] = [Flavour::Reference, Flavour::Lite, Flavour::Dense];
const DIR: &str = env!("CARGO_MANIFEST_DIR");

const STATES: [State; 9] =
    [State::NONE, State::HOT, State::PUSHED, State::FOCUSED, State::DISABLED, State::SELECTED, State::CHECKED, State::DEFAULT, State::ACTIVE];

#[test]
fn colour_schemes_are_the_ones_of_the_proof_of_concept() {
    let source = include_str!("../../../poc/janela/src/lite_colors.rs");
    let rows: Vec<&str> = source.lines().filter(|l| l.trim_start().starts_with("Scheme {")).collect();
    assert_eq!(rows.len(), 24);
    for (seed, pair) in SCHEMES.iter().enumerate() {
        for (dark, s) in pair.iter().enumerate() {
            // rows 2 and 3 of each seed are the Material calculation
            let row = rows[seed * 4 + 2 + dark];
            let get = |key: &str| {
                let at = row.find(&format!(" {key}: 0x")).unwrap_or_else(|| panic!("{key}"));
                let hex = &row[at + key.len() + 5..];
                rgb(u32::from_str_radix(&hex[..6], 16).unwrap())
            };
            let fields = [
                ("primary", s.primary), ("on_primary", s.on_primary), ("primary_container", s.primary_container),
                ("on_primary_container", s.on_primary_container), ("secondary_container", s.secondary_container),
                ("on_secondary_container", s.on_secondary_container), ("surface", s.surface), ("surface_low", s.surface_low),
                ("surface_container", s.surface_container), ("surface_high", s.surface_high), ("surface_highest", s.surface_highest),
                ("on_surface", s.on_surface), ("on_surface_variant", s.on_surface_variant), ("outline", s.outline),
                ("outline_variant", s.outline_variant), ("error", s.error), ("on_error", s.on_error),
            ];
            for (name, value) in fields {
                assert_eq!(value, get(name), "seed {seed} dark {dark} {name}");
            }
        }
        assert_eq!(Seed::ALL[seed] as usize, seed);
    }
}

#[test]
fn measures_are_the_ones_of_the_mockup() {
    let source = include_str!("../../../poc/material-desktop/index.html");
    let start = source.find("const STYLES = {").unwrap();
    let styles = &source[start..start + source[start..].find("\n};").unwrap()];
    for (flavour, key) in FLAVOURS.into_iter().zip(["m3:", "lite:", "dense:"]) {
        let block = &styles[styles.find(&format!("\n  {key}")).unwrap()..];
        let number = |name: &str| -> i32 {
            let at = block.find(&format!(" {name}: ")).unwrap_or_else(|| panic!("{name}"));
            block[at + name.len() + 3..].chars().take_while(char::is_ascii_digit).collect::<String>().parse().unwrap()
        };
        let theme = Material::new(flavour, Seed::Blue, false);
        let pairs = [
            (Size::Button, "btn"), (Size::ButtonPad, "bpad"), (Size::Field, "field"), (Size::Row, "list"), (Size::Chip, "chip"),
            (Size::Icon, "icon"), (Size::Check, "cb"), (Size::ColumnHeader, "row"), (Size::MenuBar, "bar"), (Size::Tab, "tab"),
            (Size::CardPad, "pad"), (Size::Spacing, "gap"), (Size::Gap, "lgap"), (Size::Rail, "rail"), (Size::SideBar, "railOpen"),
            (Size::SideItem, "navOpen"),
        ];
        for (size, name) in pairs {
            assert_eq!(theme.size(size), number(name), "{flavour:?} {name}");
        }
        assert_eq!(theme.text(TextRole::Button).size, number("ui"));
        assert_eq!(theme.text(TextRole::Body).size, number("body"));
        assert_eq!(theme.text(TextRole::Small).size, number("small"));
        assert_eq!(theme.text(TextRole::Title).size, number("title"));
        let sw = block[block.find(" sw: [").unwrap() + 6..].split(']').next().unwrap();
        assert_eq!(sw, format!("{}, {}", theme.size(Size::SwitchWidth), theme.size(Size::SwitchHeight)));
    }
}

#[test]
fn every_part_is_painted_inside_its_rectangle() {
    const BACK: u32 = 0x00FF_00FF;
    let elevated = |p: Part| {
        matches!(p, Part::MenuPopup | Part::Common(Common::Dialog | Common::Snackbar | Common::Tooltip | Common::Fab | Common::Card(CardKind::Elevated) | Common::Button(ButtonKind::Elevated)))
    };
    for flavour in FLAVOURS {
        let theme = Material::new(flavour, Seed::Blue, false);
        for part in every_part() {
            if let Part::Common(c) = part
                && !theme.draws(c)
            {
                assert!(matches!(c, Common::MenuTitle | Common::PopupList), "{c:?}");
                continue;
            }
            for state in STATES {
                for r in [[20, 20, 116, 60], [20, 20, 36, 36], [20, 20, 22, 90]] {
                    let image = shot(140, 110, BACK, |t| assert_eq!(theme.draw(t, part, r, state, theme.default_colors()), Drawn::Done));
                    if flavour == Flavour::Reference && elevated(part) {
                        continue;
                    }
                    for y in 0..110 {
                        for x in 0..140 {
                            let inside = x >= r[0] && x < r[2] && y >= r[1] && y < r[3];
                            assert!(inside || image.at(x, y) == BACK, "{flavour:?} {part:?} {state:?} {r:?} at {x},{y}");
                        }
                    }
                }
            }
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
        Common::Chip, Common::Badge, Common::ListRow, Common::Tab, Common::SideItem, Common::Tooltip, Common::Snackbar,
        Common::Card(CardKind::Filled), Common::CalendarDay, Common::ColumnHeader,
    ];
    for flavour in FLAVOURS {
        for seed in Seed::ALL {
            for dark in [false, true] {
                let theme = Material::new(flavour, seed, dark);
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
                    assert!(ratio >= 300, "{flavour:?} {seed:?} dark={dark} {part:?} {state:?}: {ratio}");
                }
            }
        }
    }
}

#[test]
fn system_coloured_parts_follow_the_table() {
    let theme = Material::new(Flavour::Lite, Seed::Blue, false);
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
    assert_eq!(image.at(5, 5), theme.scheme().surface_container);
}

#[test]
fn low_resolution_corners_use_no_intermediate_colour() {
    for (low, expected) in [(true, 2), (false, 3)] {
        let theme = Material::new(Flavour::Lite, Seed::Blue, false).low_resolution_corners(low);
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
    (760, match theme.flavour() {
        Flavour::Reference => 1640,
        Flavour::Lite => 1420,
        Flavour::Dense => 1200,
    })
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
        ("tab", Common::Tab, 90, size(Size::Tab), "Tab"),
        ("list row", Common::ListRow, 100, size(Size::Row), "Row"),
        ("side item", Common::SideItem, 100, size(Size::SideItem), "Side"),
    ];
    for (name, part, w, h, text) in rows {
        sh.name(name, 8, y + 6);
        for (i, s) in COLUMNS.iter().enumerate() {
            sh.common(part, [cell(i), y, cell(i) + w, y + h], *s, text);
        }
        y += h + 6;
    }
    // check box, radio, switch
    let cb = size(Size::Check);
    for (name, part, more) in [("check", Part::CheckBox, State::NONE), ("checked", Part::CheckBox, State::CHECKED), ("mixed", Part::CheckBox, State::MIXED), ("radio", Part::RadioButton, State::NONE), ("radio on", Part::RadioButton, State::CHECKED)] {
        sh.name(name, 8, y);
        for (i, s) in COLUMNS.iter().enumerate() {
            sh.part(part, [cell(i), y, cell(i) + cb, y + cb], s.with(more), "");
        }
        y += cb + 6;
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
    for (i, part) in [Common::Progress { value: 0 }, Common::Progress { value: 600 }, Common::Progress { value: 1000 }, Common::ProgressBusy { phase: 100 }].into_iter().enumerate() {
        sh.common(part, [cell(i), y + 4, cell(i) + 96, y + 4 + p], State::NONE, "");
    }
    sh.common(Common::ProgressRing { value: 650 }, [cell(4), y - 6, cell(4) + 32, y + 26], State::NONE, "");
    sh.common(Common::ProgressRingBusy { phase: 40 }, [cell(5), y - 6, cell(5) + 32, y + 26], State::NONE, "");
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
        sh.part(Part::MenuItem, [104, iy, 296, iy + item], s, label);
        if s == State::CHECKED {
            sh.part(Part::MenuCheck, [108, iy, 132, iy + item], s, "");
            sh.part(Part::MenuArrow, [268, iy, 292, iy + item], s, "");
        }
        iy += item;
    }
    // surfaces
    for (i, (name, part)) in [("card", Common::Card(CardKind::Filled)), ("elevated", Common::Card(CardKind::Elevated)), ("outlined", Common::Card(CardKind::Outlined)), ("dialog", Common::Dialog)].into_iter().enumerate() {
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
    sh.common(Common::ColumnHeader, [350, y - 4, 450, y - 4 + size(Size::ColumnHeader)], State::NONE, "Name");
    sh.common(Common::ColumnHeader, [450, y - 4, 550, y - 4 + size(Size::ColumnHeader)], State::HOT, "Size");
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
    sh.common(Common::Tab, [568, y, 658, y + 36], State::SELECTED, "Tab");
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
    let band = [r[0] + caption.border + 8, r[1] + caption.border, r[0] + 260, client[1]];
    let ink = sh.env.label(Part::Common(shape), base);
    sh.env.draw_text(sh.t, TextRole::Caption, "Mail - Universal UI", band, Align::Start, ink);
    let mut x = r[2] - caption.border - caption.order.len() as i32 * caption.width;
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
    sh.common(Common::Dialog, [460, 490, 680, 590], State::NONE, "Delete?");
    sh.common(Common::Button(ButtonKind::Text), [580, 550, 664, 582], State::NONE, "Delete");
}

fn sheets() -> [(&'static str, Material); 3] {
    [
        ("lite-light", Material::new(Flavour::Lite, Seed::Blue, false)),
        ("reference-dark", Material::new(Flavour::Reference, Seed::Purple, true)),
        ("dense-light", Material::new(Flavour::Dense, Seed::Green, false).low_resolution_corners(true)),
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
    let theme = Material::new(Flavour::Lite, Seed::Blue, false);
    uui_testkit::every::assert_edges(&theme);
    uui_testkit::every::assert_edge_colours(&theme);
}

#[test]
fn navigation_bar_is_the_one_of_universal_material() {
    let theme = Material::new(Flavour::Reference, Seed::Blue, false);
    assert_eq!(theme.size(Size::NavigationBar), 64);
    // the pill of the chosen item, 56 by 32
    let image = painted((100, 64), |t| {
        theme.draw(t, Part::Common(Common::NavigationItem), [0, 0, 100, 64], State::SELECTED, theme.default_colors());
    });
    let inked: Vec<i32> = (0..100).filter(|x| image.at(*x, 20) != 0x00FF_00FF).collect();
    assert_eq!((inked[0], inked.len()), (22, 56));
}

#[test]
fn the_focus_ring_shows_on_every_focusable_part() {
    let focusable = [
        Common::Button(ButtonKind::Filled), Common::Button(ButtonKind::Outlined), Common::IconButton(IconButtonKind::Standard), Common::Fab,
        Common::Switch { position: 0 }, Common::Switch { position: 1000 }, Common::SliderThumb, Common::Tab, Common::Segment(Place::Middle),
        Common::Chip, Common::Card(CardKind::Filled), Common::ListRow, Common::SideItem, Common::RailItem, Common::CalendarDay,
        Common::Field { kind: FieldKind::Outlined, notch: None }, Common::Field { kind: FieldKind::Filled, notch: None },
        Common::ExpanderHeader, Common::TreeToggle,
    ];
    for flavour in FLAVOURS {
        let theme = Material::new(flavour, Seed::Blue, false);
        for part in focusable {
            let paint = |s| {
                painted((80, 60), |t| {
                    theme.draw(t, Part::Common(part), inset([0, 0, 80, 60], 8), s, theme.default_colors());
                })
            };
            assert_ne!(paint(State::NONE), paint(State::FOCUSED), "{flavour:?} {part:?}");
        }
    }
}
