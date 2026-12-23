// SPDX-License-Identifier: MPL-2.0

//! States, what is inherited, the keyboard, accessibility and partial paint.

use uui_controls::{Button, Icon};
use uui_core::{Action, ButtonKind, CardKind, ColorRole, Corner, Cursor, Env, Flex, Key, Mods, NodeId, Role, Scale, Style as Theme, TextRole, Ui, Value, shape};
use uui_testkit::{BlockText, Plain, assert_accessible, assert_partial_repaint, click, press, shot, shot_ui};
use uui_theme_era::Classic;
use uui_theme_material::{Material, Seed};
use uui_view::prelude::*;
use uui_view::{Div, Ids, Styled, Text};

const SIZE: (i32, i32) = (200, 120);

fn themed(style: Box<dyn Theme>, frame: Box<dyn Theme>, view: Div) -> (Ui, Ids) {
    let mut ui = Ui::new(Env::new(style, frame, Box::<BlockText>::default()), Flex::column().pad(10));
    let root = ui.root();
    let ids = view.build_ids(&mut ui, root);
    ui.resize(SIZE.0, SIZE.1);
    ui.layout();
    (ui, ids)
}

fn plain(view: Div) -> (Ui, Ids) {
    themed(Box::<Plain>::default(), Box::<Plain>::default(), view)
}

/// The colour in the middle of a node, or of its first letter.
fn at(ui: &mut Ui, id: NodeId) -> u32 {
    let r = ui.rect(id);
    let letter = ui.get::<Text>(id).is_some();
    let (x, y) = if letter { (r[0] + 2, (r[1] + r[3]) / 2) } else { ((r[0] + r[2]) / 2, (r[1] + r[3]) / 2) };
    shot_ui(ui, SIZE).at(x, y)
}

fn over(ui: &mut Ui, id: NodeId) {
    let r = ui.rect(id);
    ui.pointer_move((r[0] + r[2]) / 2, (r[1] + r[3]) / 2);
}

#[test]
fn the_states_have_an_order_of_their_own() {
    // told in another order in the source
    let (mut ui, ids) = plain(
        div().id("a").h(40).command(7).bg(rgb(0x111111))
            .disabled(|s| s.bg(rgb(0x555555)))
            .active(|s| s.bg(rgb(0x444444)))
            .hover(|s| s.bg(rgb(0x333333)))
            .focus(|s| s.bg(rgb(0x222222))),
    );
    let a = ids.get("a");
    assert_eq!(at(&mut ui, a), 0x111111);
    press(&mut ui, Key::Tab);
    assert_eq!(at(&mut ui, a), 0x222222);
    over(&mut ui, a);
    assert_eq!(at(&mut ui, a), 0x333333);
    ui.pointer_down(100, 30, 1, uui_core::Button::Main, Mods::default());
    assert_eq!(at(&mut ui, a), 0x444444);
    ui.pointer_up(100, 30);
    assert_eq!(ui.poll().map(|e| (e.source, e.action)), Some((a, Action::Command(7))));
    ui.set_enabled(a, false);
    assert_eq!(at(&mut ui, a), 0x555555);
}

#[test]
fn a_state_changes_only_what_it_says() {
    let (mut ui, ids) = plain(div().id("a").h(40).border(3).border_color(rgb(0x0000FF)).bg(rgb(0x00FF00)).hover(|s| s.border_color(rgb(0xFF0000))));
    let a = ids.get("a");
    over(&mut ui, a);
    let s = shot_ui(&mut ui, SIZE);
    assert_eq!([s.at(11, 30), s.at(100, 30)], [0xFF0000, 0x00FF00]);
    // a veil goes over the background
    let (mut ui, ids) = plain(div().id("a").h(40).bg(rgb(0xFFFFFF)).hover(|s| s.tint(rgb(0).alpha(50))));
    let a = ids.get("a");
    over(&mut ui, a);
    assert_eq!(at(&mut ui, a), shape::mix(0xFFFFFF, 0, 127));
}

#[test]
fn texts_take_the_colour_and_the_font_around_them() {
    let (mut ui, ids) = plain(
        div().id("a").clickable().text_color(rgb(0x102030)).text_xl().hover(|s| s.text_color(rgb(0x405060)))
            .child(text("one").id("one"))
            .child(div().child(div().text_xs().child(text("two").id("two"))))
            .child(div().text_color(ColorRole::Error).child(text("three").id("three"))),
    );
    let [a, one, two, three] = ["a", "one", "two", "three"].map(|k| ids.get(k));
    // a title has lines of 22, and a small text of 16
    assert_eq!([one, two].map(|id| { let r = ui.rect(id); r[3] - r[1] }), [22, 16]);
    assert_eq!([one, two, three].map(|id| at(&mut ui, id)), [0x102030, 0x102030, 0xC03030]);
    ui.pointer_move(ui.rect(a)[2] - 2, ui.rect(a)[1] + 2);
    assert_eq!([one, two, three].map(|id| at(&mut ui, id)), [0x405060, 0x405060, 0xC03030]);
    ui.set_enabled(a, false);
    assert_eq!([one, two].map(|id| at(&mut ui, id)), [0xA0A0A0; 2]);
}

#[test]
fn a_group_tells_what_is_inside() {
    let (mut ui, ids) = plain(
        div().id("card").group().p_4()
            .child(div().id("mark").h(10).bg(rgb(0x111111)).group_hover(|s| s.bg(rgb(0x222222))))
            // out of the rectangle of the group: painted again all the same
            .child(div().id("out").absolute().left(0).bottom(-40).w(20).h(20).bg(rgb(0x111111)).group_hover(|s| s.bg(rgb(0x333333)))),
    );
    let [card, mark, out] = ["card", "mark", "out"].map(|k| ids.get(k));
    let mut pixels = shot_ui(&mut ui, SIZE).pixels;
    _ = ui.take_damage();
    let r = ui.rect(card);
    ui.pointer_move(r[0] + 1, r[1] + 1);
    for clip in ui.take_damage() {
        let mut t = uui_render(&mut pixels);
        uui_core::Target::set_clip(&mut t, clip);
        ui.paint(&mut t);
    }
    let get = |ui: &Ui, id| { let r = ui.rect(id); pixels[((r[1] + r[3]) / 2 * SIZE.0 + (r[0] + r[2]) / 2) as usize] };
    assert_eq!([get(&ui, mark), get(&ui, out)], [0x222222, 0x333333]);
    assert!(shot_ui(&mut ui, SIZE).pixels == pixels);
}

fn uui_render(pixels: &mut [u32]) -> uui_render_soft::Pixels<'_> {
    uui_render_soft::Pixels::new(pixels, SIZE.0, SIZE.1)
}

#[test]
fn the_keyboard_and_the_pointer_press_it() {
    let (mut ui, ids) = plain(h_flex().child(div().id("a").command(1).p_2().child("One")).child(div().id("b").clickable().p_2().child("Two").child(Button::new("In").id("in"))));
    let [a, b, inner] = ["a", "b", "in"].map(|k| ids.get(k));
    assert_eq!(ui.tab_order(), [a, b, inner]);
    press(&mut ui, Key::Tab);
    assert!(press(&mut ui, Key::Enter) && press(&mut ui, Key::Space));
    press(&mut ui, Key::Tab);
    press(&mut ui, Key::Enter);
    press(&mut ui, Key::Tab);
    // the button inside keeps its keys, and its press
    press(&mut ui, Key::Enter);
    click(&mut ui, inner);
    // let go outside
    let r = ui.rect(a);
    ui.pointer_down(r[0] + 3, r[1] + 3, 1, uui_core::Button::Main, Mods::default());
    ui.pointer_up(190, 110);
    let got: Vec<_> = core::iter::from_fn(|| ui.poll()).map(|e| (e.source, e.action)).collect();
    assert_eq!(got, [(a, Action::Command(1)), (a, Action::Command(1)), (b, Action::Click), (inner, Action::Click), (inner, Action::Click)]);
    over(&mut ui, a);
    assert_eq!(ui.cursor(), Cursor::Hand);
}

#[test]
fn the_shape_of_the_pointer_goes_down() {
    let (mut ui, ids) = plain(div().cursor_text().child(div().child(text("abc").id("t"))).child(div().id("d").cursor_default().h(20)));
    over(&mut ui, ids.get("t"));
    assert_eq!(ui.cursor(), Cursor::Text);
    over(&mut ui, ids.get("d"));
    assert_eq!(ui.cursor(), Cursor::Arrow);
}

#[test]
fn a_screen_reader_hears_the_texts_once() {
    let (mut ui, ids) = plain(
        v_flex()
            .child(div().heading(2).text_xl().child("Plans"))
            .child(div().id("a").command(1).child(div().child("Pro")).child(div().child("9 a month")))
            .child(div().id("i").command(2).tooltip("Close").child(Icon::Close))
            .child(div().id("n").command(3).aria_label("Save the file").child("Save"))
            .child("Loose text"),
    );
    assert_accessible(&mut ui);
    let told: Vec<_> = ui.access().into_iter().map(|n| (n.access.role, n.access.name)).collect();
    let name = |s: &str| s.to_string();
    assert_eq!(told, [(Role::Heading, name("Plans")), (Role::Button, name("Pro 9 a month")), (Role::Button, name("Close")), (Role::Button, name("Save the file")), (Role::Text, name("Save")), (Role::Text, name("Loose text"))]);
    ui.get_mut::<Styled>(ids.get("a")).unwrap().set_checked(true);
    assert_eq!(ui.access()[1].access.checked, Some(uui_core::Checked::On));
    ui.activate_node(ids.get("a"));
    assert_eq!(ui.poll().map(|e| e.action), Some(Action::Command(1)));
}

fn every_look() -> Div {
    div().p_3().rounded_xl().shadow_lg().bg(ColorRole::View).border_1().group()
        .child(h_flex().gap_2()
            .child(div().command(1).surface(Surface::Button(ButtonKind::Tonal)).px_3().py_1().child("Tonal"))
            .child(div().command(2).rounded_full().bg(ColorRole::Accent).text_color(ColorRole::OnAccent).px_3().hover(|s| s.shadow_md()).child("Pill"))
            .child(div().surface(Surface::Card(CardKind::Elevated)).p_1().child(Icon::Star)))
        .child(div().h(30).mt_1().overflow_y_scroll().border_2().rounded_md().child("a b c d e f g h i j k l m n o p q r s t u v w x y z a b c d e f g h i j k l m n o p"))
        .child(div().absolute().top(-6).right(-6).size(12).rounded_full().bg(ColorRole::Error).group_hover(|s| s.bg(ColorRole::Accent)))
}

#[test]
fn a_partial_paint_is_exact() {
    for scale in [Scale::ONE, Scale::ratio(3, 2)] {
        for dark in [false, true] {
            let make = || Box::new(Material::new(Seed::ALL[0], dark));
            for (style, frame) in [(make() as Box<dyn Theme>, make() as Box<dyn Theme>), (Box::new(Classic::w9x()), Box::new(Classic::w9x())), (Box::new(Classic::w10()), Box::new(Classic::w10()))] {
                let (mut ui, _) = themed(style, frame, every_look());
                ui.set_scale(scale);
                assert_partial_repaint(&mut ui, SIZE);
                // what each move leaves is what painting it all gives
                let mut pixels = shot_ui(&mut ui, SIZE).pixels;
                _ = ui.take_damage();
                for step in 0..60 {
                    let (x, y) = (step * 37 % SIZE.0, step * 23 % SIZE.1);
                    match step % 5 {
                        3 => ui.pointer_down(x, y, 1, uui_core::Button::Main, Mods::default()),
                        4 => ui.pointer_up(x, y),
                        _ => ui.pointer_move(x, y),
                    }
                    if step % 7 == 0 {
                        ui.key(Key::Tab, Mods::default());
                    }
                    ui.tick(step as u32 * 40);
                    for clip in ui.take_damage() {
                        let mut t = uui_render(&mut pixels);
                        uui_core::Target::set_clip(&mut t, clip);
                        uui_core::Target::fill(&mut t, clip, 0xFF00FF);
                        ui.paint(&mut t);
                    }
                    let whole = shot(SIZE.0, SIZE.1, 0xFF00FF, |t| ui.paint(t)).pixels;
                    let bad = whole.iter().zip(&pixels).position(|(a, b)| a != b).map(|i| (i as i32 % SIZE.0, i as i32 / SIZE.0));
                    assert_eq!(bad, None, "step {step} {scale:?} dark {dark}");
                }
            }
        }
    }
}

#[test]
fn a_theme_and_a_token_change_it() {
    let (mut ui, ids) = plain(div().id("a").h(40).bg(ColorRole::Accent).p(Size::CardPad).child(div().id("in").h(5)));
    let [a, inner] = ["a", "in"].map(|k| ids.get(k));
    assert_eq!((at(&mut ui, a), ui.rect(inner)[0]), (0x3060C0, 23));
    assert!(ui.set_token("uui.color.accent", Some(Value::Color(0x123456))) && ui.set_token("uui.size.card-pad", Some(Value::Px(20))));
    assert_eq!((at(&mut ui, a), ui.rect(inner)[0]), (0x123456, 30));
    let material = Material::new(Seed::ALL[0], true);
    let want = material.color(ColorRole::Accent);
    ui.set_styles(Box::new(material), Box::<Plain>::default());
    assert_eq!(at(&mut ui, a), want);
}

use uui_core::Size;

#[test]
fn a_style_can_change_after() {
    let (mut ui, ids) = plain(div().id("a").child(div().id("b").child(text("abc").id("t"))));
    let [a, b, t] = ["a", "b", "t"].map(|k| ids.get(k));
    assert!(restyle(&mut ui, a, |s| s.text_xl().p(5).bg(rgb(0xAABBCC))));
    ui.layout();
    // letters of 8 and a line of 22, one more in a bold font
    assert_eq!(ui.rect(t), [15, 15, 185, 37]);
    assert_eq!(shot_ui(&mut ui, SIZE).at(12, 12), 0xAABBCC);
    // the nearest one still wins
    assert!(restyle(&mut ui, b, |s| s.text_role(TextRole::Small)) && restyle(&mut ui, a, |s| s.text_2xl()));
    ui.layout();
    assert_eq!(ui.rect(t)[3] - ui.rect(t)[1], 16);
    // and what is added later inherits too
    let more = div().child("x").build(&mut ui, a);
    ui.layout();
    assert_eq!(ui.rect(more)[3] - ui.rect(more)[1], 28);
    assert!(!restyle(&mut ui, t, |s| s.p(1)));
    ui.get_mut::<Text>(t).unwrap().set_text("abcdef");
    assert_eq!(ui.get::<Text>(t).unwrap().text(), "abcdef");
}

#[test]
fn a_text_is_cut_where_told() {
    let long = "aaaa bbbb cccc dddd";
    let height = |s: fn(Div) -> Div| {
        let (ui, ids) = plain(div().w(60).child(s(div().id("a")).child(long)));
        let r = ui.rect(ids.get("a"));
        r[3] - r[1]
    };
    assert_eq!([height(|d| d), height(|d| d.truncate()), height(|d| d.line_clamp(1)), height(|d| d.whitespace_nowrap())], [36, 18, 18, 18]);
    let drawn = |s: fn(Div) -> Div| {
        let (mut ui, _) = plain(div().w(60).child(s(div()).child(long)));
        let s = shot_ui(&mut ui, SIZE);
        // letters stay in the 60 pixels of the box
        (70..SIZE.0).all(|x| (0..SIZE.1).all(|y| s.at(x, y) == 0xFF00FF))
    };
    assert!(drawn(|d| d.truncate()) && drawn(|d| d.line_clamp(1)));
}

#[test]
fn round_corners_of_the_theme() {
    let (mut ui, ids) = plain(div().id("a").h(40).rounded(Corner::Card).bg(rgb(0x00FF00)));
    let r = ui.rect(ids.get("a"));
    assert_eq!(shot_ui(&mut ui, SIZE).at(r[0], r[1]), 0xFF00FF);
    ui.set_token("uui.corner.card", Some(Value::Px(0)));
    assert_eq!(shot_ui(&mut ui, SIZE).at(r[0], r[1]), 0x00FF00);
}

#[test]
fn a_translucent_border_follows_the_corners() {
    let draw = |alpha: u8| {
        let (mut ui, ids) = plain(div().id("a").size(40).rounded_full().bg(rgb(0xFFFFFF)).border_1().border_color(rgb(0).alpha(alpha)));
        let r = ui.rect(ids.get("a"));
        (shot_ui(&mut ui, SIZE), r)
    };
    let ((half, r), (whole, _)) = (draw(50), draw(100));
    assert_eq!(half.at(r[0], r[1]), 0xFF00FF);
    // once at the top, and half of what an opaque one is everywhere
    assert_eq!(half.at(r[0] + 20, r[1]), shape::mix(0xFFFFFF, 0, 127));
    for y in r[1]..r[3] {
        for x in r[0]..r[2] {
            let touched = |c: u32| c != 0xFFFFFF && c != 0xFF00FF;
            assert!(!touched(half.at(x, y)) || touched(whole.at(x, y)), "{x}, {y}");
        }
    }
}

#[test]
fn a_box_cuts_at_the_widths_it_is_told() {
    let at = |width: i32, view: Div| {
        let mut ui = Ui::new(Env::new(Box::<Plain>::default(), Box::<Plain>::default(), Box::<BlockText>::default()), Flex::column());
        let root = ui.root();
        view.w(40).h(20).child(div().w(200).h(100).bg(rgb(0x0000FF))).build(&mut ui, root);
        shot_ui(&mut ui, (width, 120)).at(150, 80) == 0x0000FF
    };
    let from = || div().sm(|s| s.overflow_hidden());
    assert_eq!([at(600, from()), at(700, from())], [true, false]);
    let until = || div().overflow_hidden().sm(|s| s.overflow_visible());
    assert_eq!([at(600, until()), at(700, until())], [false, true]);
    // and scrolls
    let mut ui = Ui::new(Env::new(Box::<Plain>::default(), Box::<Plain>::default(), Box::<BlockText>::default()), Flex::column());
    let root = ui.root();
    let ids = div().h(20).sm(|s| s.overflow_y_scroll()).child(div().h(100).id("in")).build_ids(&mut ui, root);
    for (width, top) in [(600, 0), (700, -30)] {
        ui.resize(width, 120);
        ui.layout();
        ui.pointer_move(10, 10);
        ui.wheel(10, 10, 30);
        ui.layout();
        assert_eq!(ui.rect(ids.get("in"))[1], top);
    }
}

#[test]
fn a_state_changes_the_shape_of_the_pointer() {
    let (mut ui, ids) = plain(
        div().cursor_ew_resize()
            .child(div().id("a").command(1).h(20).hover(|s| s.cursor_text()).active(|s| s.cursor_ns_resize()).disabled(|s| s.cursor_pointer()).child(text("abc").id("t")))
            .child(div().id("b").command(2).h(20)),
    );
    over(&mut ui, ids.get("t"));
    assert_eq!(ui.cursor(), Cursor::Text);
    let r = ui.rect(ids.get("t"));
    ui.pointer_down(r[0] + 1, r[1] + 1, 1, uui_core::Button::Main, Mods::default());
    assert_eq!(ui.cursor(), Cursor::SizeVertical);
    ui.pointer_up(r[0] + 1, r[1] + 1);
    ui.set_enabled(ids.get("a"), false);
    over(&mut ui, ids.get("t"));
    assert_eq!(ui.cursor(), Cursor::Hand);
    // the hand is that of what can be pressed
    over(&mut ui, ids.get("b"));
    assert_eq!(ui.cursor(), Cursor::Hand);
    ui.set_enabled(ids.get("b"), false);
    over(&mut ui, ids.get("b"));
    assert_eq!(ui.cursor(), Cursor::Arrow);
}
