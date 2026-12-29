// SPDX-License-Identifier: MPL-2.0

//! The rules of `docs/ribbon.md` §1, by pointer, by keyboard and through assistive technology.

mod common;

use common::*;
use uui_core::*;
use uui_overlays::MenuEntry;
use uui_ribbon::*;
use uui_testkit::{Twins, assert_accessible, assert_partial_repaint};

const SIZE: (i32, i32) = (900, 400);
/// The themes of the four looks of tabs: attached, a group of segments, a mark below them, and segments with a mark.
const LOOKS: [&str; 4] = ["w10", "macos", "material", "winui"];

#[test]
fn the_button_the_keys_and_two_clicks_change_the_form() {
    for style in LOOKS {
        let mut w = Window::new(style, SIZE);
        w.click("Collapse into toolbars");
        assert_eq!(w.ribbon().form(), Form::Toolbars);
        w.click("Show the ribbon");
        assert_eq!(w.ribbon().form(), Form::Ribbon);
        w.activate("Collapse into toolbars");
        assert_eq!(w.ribbon().form(), Form::Toolbars);
        w.focus("Show the ribbon");
        w.key(Key::Enter);
        assert_eq!(w.ribbon().form(), Form::Ribbon);
        w.double_click("Home");
        assert_eq!(w.ribbon().form(), Form::Toolbars);
        // from inside a toolbar, twice
        w.focus("Cut");
        assert!(w.ctrl_f1());
        assert_eq!(w.ribbon().form(), Form::Ribbon);
        assert!(w.ui.focus().is_some_and(|f| w.ui.rect(f) != [0; 4]), "the focus went to something that is seen");
        assert!(w.ctrl_f1());
        assert_eq!(w.ribbon().form(), Form::Toolbars);
        // the app passes it on when the focus is elsewhere
        let id = w.nodes.ribbon;
        assert!(Ribbon::key(&mut w.ui, id, Key::Function(1), Mods { ctrl: true, ..Mods::default() }));
        assert_eq!(w.ribbon().form(), Form::Ribbon);
        assert!(!Ribbon::key(&mut w.ui, id, Key::Escape, Mods::default()));
    }
}

#[test]
fn a_tab_shows_its_groups_and_a_command_has_one_state() {
    for style in LOOKS {
        let mut w = Window::new(style, SIZE);
        w.commands();
        assert!(w.has("Bold") && !w.has("Table"));
        w.click("Insert");
        assert!(w.has("Table") && !w.has("Bold"));
        w.click("Home");
        w.click("Bold");
        assert!(w.ribbon().is_on(BOLD));
        assert_eq!(w.commands(), [BOLD]);
        w.click("Collapse into toolbars");
        assert_eq!(w.find("Bold").access.checked, Some(Checked::On));
        w.focus("Bold");
        w.key(Key::Space);
        assert!(!w.ribbon().is_on(BOLD));
        // one of a set
        w.activate("Centre");
        assert!(w.ribbon().is_on(CENTRE) && !w.ribbon().is_on(LEFT));
        assert_eq!(w.commands(), [BOLD, CENTRE]);
        w.click("Show the ribbon");
        assert_eq!(w.find("Centre").access.checked, Some(Checked::On));
        w.click("Right");
        assert!(w.ribbon().is_on(RIGHT) && !w.ribbon().is_on(CENTRE));
        // a press on the one that is on leaves it on
        w.click("Right");
        assert!(w.ribbon().is_on(RIGHT));
    }
}

#[test]
fn over_the_toolbars_the_tabs_are_menus_with_every_command() {
    for style in LOOKS {
        let mut w = Window::bars(style, SIZE);
        w.commands();
        assert_eq!(w.find("Home").access.role, Role::MenuItem);
        w.click("Home");
        assert_eq!(w.ui.layer_count(), 1);
        // a small group is in line, a larger one opens from its name
        for name in ["Cut", "Paste", "Bullets", "Style", "Find"] {
            assert!(w.has(name) || w.all(name).iter().any(|n| n.access.role == Role::MenuItem), "{name} in the menu: {:?}", w.names());
        }
        let font = w.all("Font").into_iter().find(|n| n.access.role == Role::MenuItem).expect("the group of 6 commands");
        assert_eq!(font.access.popup, Some(Popup::Menu));
        // its bold is that of the toolbar
        w.ui.access_do(font.id, font.item, AccessAction::Expand);
        w.ui.layout();
        let bold = w.all("Bold").into_iter().find(|n| n.access.role == Role::MenuItem).unwrap();
        w.ui.access_do(bold.id, bold.item, AccessAction::Activate);
        w.ui.layout();
        assert!(w.ribbon().is_on(BOLD));
        assert_eq!((w.commands(), w.ui.layer_count()), (vec![BOLD], 0));
        assert!(w.all("Font: Settings…").is_empty());
    }
}

#[test]
fn a_tab_may_open_its_ribbon_over_the_document() {
    let tabs: Vec<RibbonTab> = tabs().into_iter().map(|t| t.over_bars(OverBars::Open)).collect();
    for style in LOOKS {
        let ribbon = Ribbon::new("Letter", tabs.clone()).arrangement(arrangement()).form_at_first(Form::Toolbars);
        let mut w = Window::with(style, SIZE, ribbon);
        w.commands();
        // with all of them so, they are still tabs, with none chosen
        assert_eq!(w.find("Home").access.role, Role::Tab);
        assert_eq!(w.find("Home").access.selected, Some(false));
        w.click("Home");
        assert_eq!(w.ui.layer_count(), 1);
        assert_eq!(w.find("Home").access.selected, Some(true));
        assert!(w.has("Copy format"));
        w.picture(&format!("{style}-over"));
        assert_partial_repaint(&mut w.ui, w.size);
        // a tool of it does its command and closes it
        w.click("Copy format");
        assert_eq!((w.commands(), w.ui.layer_count()), (vec![BRUSH], 0));
        assert_eq!(w.find("Home").access.selected, Some(false));
        w.click("Home");
        assert!(w.key(Key::Escape));
        assert_eq!(w.ui.layer_count(), 0);
        // the arrows do not open them
        w.focus("Home");
        w.key(Key::Right);
        assert_eq!(w.ui.layer_count(), 0);
        w.key(Key::Enter);
        assert_eq!(w.ui.layer_count(), 1);
        // a screen with no menu opens itself
        w.key(Key::Escape);
        w.click("File");
        assert_eq!(w.ribbon().screen(), Some(0));
    }
}

#[test]
fn a_screen_covers_and_gives_the_focus_back() {
    for style in LOOKS {
        for cover in [Cover::Window, Cover::Below] {
            let mut tabs = tabs();
            tabs[0] = RibbonTab::screen("File", cover);
            for form in [Form::Ribbon, Form::Toolbars] {
                let ribbon = Ribbon::new("Letter", tabs.clone()).arrangement(arrangement()).tab_at_first(1).form_at_first(form);
                let mut w = Window::with(style, SIZE, ribbon);
                let page = w.ui.add(w.nodes.screen(0).unwrap(), uui_controls::Button::new("Open a letter"));
                w.ui.layout();
                assert!(!w.has("Open a letter"));
                // the arrows go past it
                w.focus("Home");
                w.key(Key::Left);
                assert_eq!(w.ribbon().screen(), None, "{style} {form:?}");
                w.key(Key::Enter);
                assert_eq!(w.ribbon().screen(), Some(0), "{style} {form:?} {cover:?}");
                assert_eq!(w.ui.focus(), Some(page));
                // nothing under it is reached
                assert!(!w.has("Bold") && !w.has("Cut") && !w.has("Document"), "{:?}", w.names());
                assert_eq!(w.has("Home"), cover == Cover::Below);
                w.picture(&format!("{style}-{form:?}-screen-{cover:?}"));
                assert_partial_repaint(&mut w.ui, w.size);
                assert_accessible(&mut w.ui);
                assert!(w.key(Key::Escape));
                assert_eq!(w.ribbon().screen(), None);
                assert_eq!(w.ui.focus(), Some(w.find("File").id));
                if cover == Cover::Below {
                    // its tab leaves it, and another opens
                    w.click("File");
                    w.click("File");
                    assert_eq!(w.ribbon().screen(), None);
                    w.click("File");
                    w.click("Insert");
                    assert_eq!(w.ribbon().screen(), None);
                    if form == Form::Ribbon {
                        assert_eq!(w.ribbon().tab(), 2);
                    }
                    w.key(Key::Escape);
                }
                // a change of form leaves it
                let id = w.nodes.ribbon;
                Ribbon::visit(&mut w.ui, id, 0);
                assert_eq!(w.ribbon().screen(), Some(0));
                assert_eq!(w.ui.focus(), Some(page));
                assert!(w.ctrl_f1());
                assert_eq!(w.ribbon().screen(), None);
                assert_ne!(w.ribbon().form(), form);
            }
        }
    }
}

#[test]
fn a_menu_of_a_tab_over_the_toolbars_sends_to_a_screen() {
    let mut w = Window::bars("w10", SIZE);
    w.commands();
    w.click("File");
    assert_eq!(w.ribbon().screen(), None);
    w.click("New…");
    assert_eq!(w.commands(), [NEW]);
    let id = w.nodes.ribbon;
    // the app answers it
    Ribbon::visit(&mut w.ui, id, 0);
    assert_eq!(w.ribbon().screen(), Some(0));
    // with nothing to focus, the screen takes it, and Escape works
    assert_eq!(w.ui.focus(), w.nodes.screen(0));
    assert!(w.key(Key::Escape));
    assert_eq!(w.ribbon().screen(), None);
}

#[test]
fn what_opens_from_a_tool_and_the_colour_it_shows() {
    for style in LOOKS {
        let mut w = Window::new(style, SIZE);
        w.commands();
        // a box
        w.click("Font");
        assert_eq!(w.ui.layer_count(), 1);
        w.activate("Verdana");
        assert_eq!((w.ribbon().chosen(FONT), w.commands(), w.ui.layer_count()), (Some(5), vec![FONT], 0));
        assert_eq!(w.find("Font").access.value.as_deref(), Some("Verdana"));
        // the arrow half of a split one, a colour
        assert_eq!(w.ribbon().swatch(INK), Some(0xC0392B));
        let arrow = w.all("Text colour").into_iter().find(|n| n.access.popup.is_some()).unwrap();
        let (x, y) = Window::centre(arrow.rect);
        w.click_at(x, y);
        w.click("Blue");
        assert_eq!((w.ribbon().swatch(INK), w.commands()), (Some(0x1F5FAF), vec![INK]));
        // the button half applies it
        w.click("Text colour");
        assert_eq!((w.commands(), w.ui.layer_count()), (vec![INK], 0));
        // a menu of the app
        let paste = w.all("Paste").into_iter().find(|n| n.access.popup.is_some()).unwrap();
        w.ui.access_do(paste.id, paste.item, AccessAction::Expand);
        w.ui.layout();
        w.click("Text only");
        assert_eq!((w.commands(), w.ui.layer_count()), (vec![101], 0));
        // a component of the app
        w.click("Insert");
        w.click("Table");
        assert_eq!(w.ui.layer_count(), 1);
        assert_accessible(&mut w.ui);
        w.picture(&format!("{style}-own"));
        assert!(w.key(Key::Escape));
        assert_eq!(w.ui.layer_count(), 0);
    }
}

#[test]
fn the_gallery_opens_over_itself() {
    for style in THEMES {
        let mut w = Window::new(style, (1100, 500));
        w.commands();
        let first = w.find("Normal").rect;
        let shown = w.ui.access().iter().filter(|n| n.access.role == Role::Radio && n.access.position.is_some()).count();
        let expand = w.all("Style").into_iter().find(|n| n.access.popup == Some(Popup::List) && n.access.role == Role::Button).unwrap();
        let (x, y) = Window::centre(expand.rect);
        w.click_at(x, y);
        assert_eq!(w.ui.layer_count(), 1, "{style}");
        let over = w.all("Normal").into_iter().find(|n| n.access.role == Role::ListItem).unwrap();
        assert_eq!(over.rect, first, "{style}");
        w.picture(&format!("{style}-gallery"));
        assert_partial_repaint(&mut w.ui, w.size);
        assert_accessible(&mut w.ui);
        w.key(Key::Right);
        w.key(Key::Down);
        w.key(Key::Enter);
        let expected = 1 + shown.max(4);
        assert_eq!((w.ribbon().chosen(STYLE), w.commands(), w.ui.layer_count()), (Some(expected), vec![STYLE], 0), "{style}");
        // the chosen one is in sight
        assert!(w.has(["Normal", "No spacing", "Title", "Subtitle", "Heading 1", "Heading 2", "Quote", "Strong", "Emphasis", "Code", "Caption", "Reference"][expected]), "{style}");
        w.click_at(x, y);
        w.click("New style from the text…");
        assert_eq!((w.commands(), w.ui.layer_count()), (vec![NEWSTYLE], 0));
    }
}

#[test]
fn nothing_goes_past_its_row_at_any_width() {
    for style in THEMES {
        for bars in [false, true] {
            for width in (300..=1300).step_by(50) {
                let mut w = if bars { Window::bars(style, (width, 400)) } else { Window::new(style, (width, 400)) };
                if !bars {
                    let id = w.nodes.ribbon;
                    Ribbon::set_chosen(&mut w.ui, id, STYLE, Some(10));
                    w.ui.layout();
                }
                for n in w.ui.access() {
                    assert!(n.rect[0] >= 0 && n.rect[2] <= width, "{style} {width} {bars}: {:?} {:?} {:?}", n.access.role, n.access.name, n.rect);
                }
                if !bars && w.has("Caption") {
                    assert_eq!(w.find("Caption").access.checked, Some(Checked::On));
                }
            }
        }
    }
}

#[test]
fn every_form_is_accessible_and_repaints_in_parts() {
    for style in THEMES {
        for width in [300, 640, 1000] {
            let mut w = Window::new(style, (width, 420));
            assert_accessible(&mut w.ui);
            let mut w = Window::bars(style, (width, 420));
            assert_accessible(&mut w.ui);
            assert_partial_repaint(&mut w.ui, w.size);
            let id = w.nodes.ribbon;
            Ribbon::set_locked(&mut w.ui, id, true);
            assert_accessible(&mut w.ui);
            assert_partial_repaint(&mut w.ui, w.size);
        }
    }
}

#[test]
fn other_scales_of_the_display() {
    for style in THEMES {
        for scale in [125, 150, 200] {
            for form in [Form::Ribbon, Form::Toolbars] {
                let size = (1400, 800);
                let ribbon = Ribbon::new("Letter", tabs()).arrangement(arrangement()).tab_at_first(1).form_at_first(form);
                let mut w = Window::with(style, size, ribbon);
                w.ui.set_scale(Scale::ratio(scale, 100));
                w.ui.resize(size.0, size.1);
                w.ui.layout();
                assert_accessible(&mut w.ui);
                assert_partial_repaint(&mut w.ui, size);
                w.picture(&format!("{style}-{form:?}-{scale}"));
            }
        }
    }
}

#[test]
fn from_right_to_left_all_of_it_turns_over() {
    for style in LOOKS {
        for form in [Form::Ribbon, Form::Toolbars] {
            let size = (900, 400);
            let mut t = Twins::new(size, || {
                let ribbon = Ribbon::new("Letter", tabs()).arrangement(arrangement()).tab_at_first(1).form_at_first(form);
                Window::with(style, size, ribbon).ui
            });
            t.each(|ui| ui.layout());
            t.check(&format!("{style} {form:?}"));
        }
    }
}

#[test]
fn in_the_themes_that_move_a_toolbar_comes_from_its_group() {
    for style in THEMES {
        let mut w = Window::new(style, SIZE);
        let id = w.nodes.ribbon;
        w.ui.tick(0);
        uui_testkit::shot_ui(&mut w.ui, w.size);
        let group = w.find("Bold").rect;
        Ribbon::set_form(&mut w.ui, id, Form::Toolbars);
        w.ui.tick(16);
        w.ui.layout();
        let first = w.find("Move Font").rect;
        let document = w.find("Document").rect;
        let mut time = 16;
        for _ in 0..80 {
            time += 16;
            w.ui.tick(time);
            w.ui.layout();
            assert_partial_repaint(&mut w.ui, w.size);
        }
        let last = w.find("Move Font").rect;
        assert_eq!(w.find("Document").rect, document, "{style}: the content is in its place from the first frame");
        let moves = ["winui", "macos", "ios", "material"].contains(&style);
        assert_eq!(first != last, moves, "{style}: {first:?} {last:?} {group:?}");
        // back: the toolbars are only seen on their way, and take no press
        Ribbon::set_form(&mut w.ui, id, Form::Ribbon);
        w.ui.tick(time + 16);
        w.ui.layout();
        assert!(!w.has("Move Font"), "{style}");
        uui_testkit::shot_ui(&mut w.ui, w.size);
        w.picture(&format!("{style}-moving"));
        assert_partial_repaint(&mut w.ui, w.size);
        assert_accessible(&mut w.ui);
        for _ in 0..80 {
            time += 16;
            w.ui.tick(time);
            w.ui.layout();
        }
        assert_partial_repaint(&mut w.ui, w.size);
    }
}

#[test]
fn from_right_to_left_popups_sides_and_drags_turn_over_too() {
    for style in LOOKS {
        let size = (900, 420);
        let build = |arrangement: Arrangement, form: Form| {
            move || {
                let ribbon = Ribbon::new("Letter", tabs()).arrangement(arrangement.clone()).tab_at_first(1).form_at_first(form);
                Window::with(style, size, ribbon).ui
            }
        };
        let sides = Arrangement::new().top(&["clipboard"]).start(&["font"]).end(&["paragraph"]).bottom(&["styles"]).loose("editing", Loose { x: 100, y: 90, width: 60 });
        let mut t = Twins::new(size, build(sides, Form::Toolbars));
        t.check(&format!("{style} sides"));
        let mut w = Window::with(style, size, Ribbon::new("Letter", tabs()).arrangement(arrangement()).form_at_first(Form::Toolbars));
        let handle = Window::centre(w.find("Move Font").rect);
        let mut t = Twins::new(size, build(arrangement(), Form::Toolbars));
        t.at(handle.0, |ui, x| {
            ui.pointer_down(x, handle.1, 1, Button::Main, Mods::default());
        });
        t.at(500, |ui, x| ui.pointer_move(x, 300));
        t.check(&format!("{style} dragged"));
        t.at(500, |ui, x| ui.pointer_up(x, 300));
        t.check(&format!("{style} dropped"));
        let (a, b) = t.each(|ui| ui.get::<Ribbon>(ui.children(ui.root())[0]).unwrap().arrangement_now().to_text());
        assert_eq!(a, b);
        // the gallery over itself
        let mut w = Window::new(style, size);
        let expand = w.all("Style").into_iter().find(|n| n.access.role == Role::Button).unwrap();
        let (x, y) = Window::centre(expand.rect);
        let mut t = Twins::new(size, build(arrangement(), Form::Ribbon));
        t.click(x, y);
        t.check(&format!("{style} gallery"));
    }
}

/// The colours down a column of a picture, each once for all of its run.
fn runs(image: &uui_testkit::Shot, x: i32, rows: core::ops::Range<i32>) -> Vec<u32> {
    let mut seen: Vec<u32> = rows.map(|y| image.at(x, y)).collect();
    seen.dedup();
    seen
}

#[test]
fn no_line_is_under_menus_or_under_tabs_that_stand_alone() {
    for scale in [100, 150, 200] {
        let window = |style: &str, form: Form| {
            let mut w = Window::with(style, (1400, 600), Ribbon::new("Letter", tabs()).arrangement(arrangement()).tab_at_first(1).form_at_first(form));
            w.ui.set_scale(Scale::ratio(scale, 100));
            w.ui.resize(1400, 600);
            w.ui.layout();
            w
        };
        // at the edge of the window, where only the row of the menus and the back of the toolbars are; in 3.11 and 9x the
        // menus are in a bar in relief
        for style in ["xp", "7", "w10", "winui", "macos", "ios", "material", "material-dense"] {
            let mut w = window(style, Form::Toolbars);
            let below = w.find("Move Clipboard").rect[1];
            let image = uui_testkit::shot_ui(&mut w.ui, (1400, 600));
            let seen = runs(&image, 1, 0..below);
            assert!(seen.len() <= 2, "{style} {scale}: a line under the menus: {seen:06X?}");
        }
        for style in ["winui", "macos", "ios", "material", "material-dense"] {
            let mut w = window(style, Form::Ribbon);
            let foot = w.find("Home").rect[3];
            let image = uui_testkit::shot_ui(&mut w.ui, (1400, 600));
            // the surface of macOS goes from side to side, and begins on the last line of the row
            let end = if style == "macos" { foot - w.ui.env.stroke(1) } else { foot + w.ui.env.px(20) };
            let seen = runs(&image, 1, 0..end);
            assert_eq!(seen.len(), 1, "{style} {scale}: a line under the tabs: {seen:06X?}");
        }
    }
}

#[test]
fn the_tabs_of_winui_are_text_with_a_mark_under_the_chosen_one() {
    for scale in [100, 150, 200] {
        let size = (1400, 600);
        let mut w = Window::new("winui", size);
        w.ui.set_scale(Scale::ratio(scale, 100));
        w.ui.resize(size.0, size.1);
        w.ui.layout();
        let back = w.ui.env.style.color(ColorRole::Window);
        let accent = w.ui.env.style.color(ColorRole::Accent);
        let names = ["File", "Home", "Insert"];
        let rects = |w: &mut Window| names.map(|n| w.find(n).rect);
        let before = rects(&mut w);
        for chosen in ["Home", "Insert"] {
            w.click(chosen);
            w.ui.pointer_leave();
            assert_eq!(rects(&mut w), before, "{scale}: choosing a tab moves none");
            let image = uui_testkit::shot_ui(&mut w.ui, size);
            for (name, r) in names.into_iter().zip(before) {
                let middle = (r[0] + r[2]) / 2;
                let mark = image.at(middle, r[3] - w.ui.env.px(1) - 1);
                assert_eq!(mark, if name == chosen { accent } else { back }, "{scale} {name}, with {chosen} chosen");
                // no face and no line at its sides or above
                for (x, y) in [(r[0], (r[1] + r[3]) / 2), (r[2] - 1, (r[1] + r[3]) / 2), (middle, r[1])] {
                    assert_eq!(image.at(x, y), back, "{scale} {name}: something at {x},{y}");
                }
            }
        }
    }
}

#[test]
fn a_title_of_winui_with_its_menu_open_is_that_of_a_menu_bar() {
    let size = (900, 600);
    let mut all = tabs();
    all[0] = RibbonTab::menu("File", vec![MenuEntry::new(70, "New")]);
    let mut w = Window::with("winui", size, Ribbon::new("Letter", all).tab_at_first(1));
    let title = Part::Common(Common::MenuTitle);
    let (strong, back) = (w.ui.env.label(title, State::ACTIVE.with(State::OPEN)), w.ui.env.style.color(ColorRole::Window));
    let r = w.find("File").rect;
    // the colour of its text, and what is behind it
    let look = |w: &mut Window| {
        let shot = uui_testkit::shot_ui(&mut w.ui, size);
        let text = (r[1]..r[3]).flat_map(|y| (r[0]..r[2]).map(move |x| (x, y))).any(|(x, y)| shot.at(x, y) == strong);
        (text, shot.at((r[0] + r[2]) / 2, r[1] + w.ui.env.px(5)) != back)
    };
    assert_eq!(look(&mut w), (true, false));
    w.click("File");
    assert_eq!(w.ui.layer_count(), 1);
    assert_eq!(look(&mut w), (true, true), "with the pointer over it, where a tab gets paler");
    w.ui.pointer_leave();
    assert_eq!(look(&mut w), (true, true), "and without it");
    w.key(Key::Escape);
    assert_eq!(look(&mut w), (true, false), "closed, it is a tab again");
}

#[test]
fn the_chosen_tab_and_what_it_opens_are_one_surface() {
    for style in ["w311", "w9x", "xp", "7", "w10"] {
        let mut below = tabs();
        below[0] = RibbonTab::screen("File", Cover::Below);
        let over: Vec<RibbonTab> = tabs().into_iter().map(|t| t.over_bars(OverBars::Open)).collect();
        for (what, tabs, tab, form) in [("ribbon", tabs(), "Home", Form::Ribbon), ("over", over, "Home", Form::Toolbars), ("screen", below, "File", Form::Ribbon)] {
            for scale in [100, 150, 200] {
                let size = (900, 600);
                let ribbon = Ribbon::new("Letter", tabs.clone()).arrangement(arrangement()).tab_at_first(1).form_at_first(form);
                let mut w = Window::with(style, size, ribbon);
                w.ui.set_scale(Scale::ratio(scale, 100));
                w.ui.resize(size.0, size.1);
                w.ui.layout();
                if what != "ribbon" {
                    w.click(tab);
                }
                let r = w.find(tab).rect;
                let image = uui_testkit::shot_ui(&mut w.ui, size);
                let channel = |c: u32, s: u32| (c >> s & 0xFF) as i32;
                // beside the label, through the foot of the tab into what it opens
                let x = r[0] + 5 * scale as i32 / 100;
                for y in r[3] - 4..r[3] + 5 {
                    let (a, b) = (image.at(x, y - 1), image.at(x, y));
                    let step = [0, 8, 16].into_iter().map(|s| (channel(a, s) - channel(b, s)).abs()).max().unwrap_or(0);
                    assert!(step <= 6, "{style} {what} {scale}: a line at {x},{y}: {a:06X} then {b:06X}");
                }
            }
        }
    }
}

/// The tabs of a narrow ribbon.
#[test]
fn no_title_is_cut_while_another_has_space_around_it() {
    let names = ["File", "Home of the page", "Go", "References and notes", "View"];
    for style in THEMES {
        let make = |width: i32| {
            let tabs = names.map(|n| RibbonTab::groups(n, vec![RibbonGroup::columns(n, n, uui_controls::Icon::Copy, vec![Tool::new(1, "One", uui_controls::Icon::Copy, ToolKind::Button)])])).to_vec();
            Window::with(style, (width, 300), Ribbon::new("Letter", tabs))
        };
        let mut w = make(1200);
        let role = if w.ui.env.style.tabs() == uui_core::TabLayout::Segmented { TextRole::Segment } else { TextRole::Tab };
        // down to the width where the » comes
        for width in (200..1200).rev().step_by(9) {
            w.ui.resize(width, 300);
            w.ui.layout();
            if !names.iter().all(|n| w.has(n)) {
                break;
            }
            for n in names {
                let r = w.find(n).rect;
                assert!(r[2] - r[0] >= w.ui.env.width(role, n), "{style} {width}: {n} is {r:?}");
            }
        }
        assert!(!names.iter().all(|n| w.has(n)), "{style}: they were made narrow enough");
    }
}

/// The letters may come late, in a window where nothing else moves.
#[test]
fn the_tabs_are_measured_again_with_the_text() {
    for form in [Form::Ribbon, Form::Toolbars] {
        let mut w = Window::with("material", (330, 300), Ribbon::new("Letter", tabs()).tab_at_first(1).form_at_first(form));
        let before = w.find("Insert").rect;
        let role = if form == Form::Ribbon { "uui.text.tab.size" } else { "uui.text.menu.size" };
        assert!(w.ui.set_token(role, Some(Value::Number(9))) || w.ui.set_token(role, Some(Value::Px(9))), "{role}");
        w.ui.layout();
        assert_ne!(w.find("Insert").rect, before, "{form:?}");
    }
}
