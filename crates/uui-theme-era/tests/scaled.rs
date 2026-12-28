// SPDX-License-Identifier: MPL-2.0

//! XP-like and 7-like at every scale and with tokens changed: marks in the
//! middle, partial painting equal to the whole, and tokens that show.

use uui_testkit::every::{assert_reach, assert_tiles_equal, every_part};
use uui_testkit::marks::{MARGIN, SCALES, extent, part_shot, weight_centre};
use uui_testkit::shot;
use uui_theme::*;
use uui_theme_era::{Glass, SEVEN_LIKE_PALETTE, SevenLike, XP_PALETTE, XpLike};

const BACK: Rgb = 0x00FF_00FF;

fn themes() -> Vec<Box<dyn Style>> {
    vec![Box::new(XpLike::modern()), Box::new(XpLike::era()), Box::new(SevenLike::new(Glass::Opaque)), Box::new(SevenLike::new(Glass::Plain))]
}

fn seven(name: &str) -> Rgb {
    SEVEN_LIKE_PALETTE.iter().find(|(n, _)| *n == name).unwrap().1
}

/// The pixels of colour `ink` leave the same space on both sides of `room`,
/// given from the corner of the part.
fn assert_in_the_middle(style: &dyn Style, part: Part, size: (i32, i32), s: State, ink: Rgb, room: Rect, upright: bool) {
    let image = part_shot(style, part, size, s, BACK);
    let what = format!("{} {part:?} {size:?} at {:?}", style.name(), style.tuning().scale);
    let [x0, y0, x1, y1] = extent(&image, |c| c == ink).unwrap_or_else(|| panic!("{what}: no mark"));
    assert_eq!(x0 + x1, 2 * MARGIN + room[0] + room[2], "{what}: across, {x0}..{x1}");
    if upright {
        assert_eq!(y0 + y1, 2 * MARGIN + room[1] + room[3], "{what}: down, {y0}..{y1}");
    }
}

#[test]
fn marks_are_in_the_middle_at_every_scale() {
    for mut style in themes() {
        let xp = style.name().starts_with("XP");
        for k in SCALES {
            style.set_scale(k);
            let style = &*style;
            let (px, one) = (|v| k.px(v), k.stroke(1));
            // the box of a check box may be of any size: a cell of a table gives its own
            for side in [px(style.size(Size::Check)), px(style.size(Size::Check)) + 1] {
                let ink = if xp { XP_PALETTE.blue_600 } else { 0x00FF_FFFF };
                let mark = square_in(side, px(style.size(Size::Check)));
                for (part, s) in [(Part::CheckBox, State::CHECKED), (Part::CheckBox, State::MIXED), (Part::RadioButton, State::CHECKED)] {
                    assert_in_the_middle(style, part, (side, side), s, ink, mark, true);
                }
            }
            let ink = if xp { XP_PALETTE.cool_600 } else { seven("nevoa-700") };
            let bar = px(style.size(Size::ScrollBar));
            let line = if xp { 0 } else { one };
            for part in [ScrollPart::ArrowStart, ScrollPart::ArrowEnd] {
                assert_in_the_middle(style, Part::Scroll { part, vertical: true }, (bar, bar), State::NONE, ink, [line, 0, bar, bar], true);
                assert_in_the_middle(style, Part::Scroll { part, vertical: false }, (bar, bar), State::NONE, ink, [0, line, bar, bar], true);
            }
            let (w, h) = style.preferred(Part::DropButton).map(|(w, h)| (px(w), px(h))).unwrap();
            assert_in_the_middle(style, Part::DropButton, (w, h), State::NONE, ink, [one, 0, w, h], true);
            let row = px(style.size(Size::TreeRow));
            for s in [State::NONE, State::OPEN] {
                assert_in_the_middle(style, Part::Common(Common::TreeToggle), (px(16), row), s, ink, [0, 0, px(16), row], true);
            }
            let ink = if xp { XP_PALETTE.cool_900 } else { seven("nevoa-900") };
            for (part, w) in [(Part::MenuCheck, px(style.size(Size::MenuLead))), (Part::MenuArrow, px(12))] {
                let h = px(style.size(Size::MenuItem));
                assert_in_the_middle(style, part, (w, h), State::NONE, ink, [0, 0, w, h], true);
            }
            // the lines of a thumb of any length
            let ink = if xp { XP_PALETTE.blue_50 } else { seven("nevoa-400") };
            for long in 40..48 {
                let long = px(long);
                let image = part_shot(style, Part::Scroll { part: ScrollPart::Thumb, vertical: true }, (bar, long), State::NONE, BACK);
                // off the border, that in the 7-like has the same colour
                let d = 3 * one;
                let inside = shot(bar, long, BACK, |t| {
                    for (y, x) in (d..long - d).flat_map(|y| (d + line..bar - d).map(move |x| (y, x))) {
                        t.fill([x, y, x + 1, y + 1], image.at(MARGIN + x, MARGIN + y));
                    }
                });
                let [x0, y0, x1, y1] = extent(&inside, |c| c == ink).expect("grip");
                assert_eq!((x0 + x1, y0 + y1), (line + bar, long), "{} grip of {long} at {k:?}", style.name());
            }
            let c = style.caption().scaled(k);
            for button in [CaptionButton::Minimize, CaptionButton::Maximize, CaptionButton::Restore, CaptionButton::Close, CaptionButton::Help] {
                let w = if button == CaptionButton::Close { c.close_width } else { c.width };
                let part = Part::CaptionButton(button);
                let ink = rgb(style.label(part, State::ACTIVE, style.default_colors()).color);
                // the bar of the minimize button stays low
                assert_in_the_middle(style, part, (w, c.button_height), State::ACTIVE, ink, [0, 0, w, c.button_height], button != CaptionButton::Minimize);
            }
        }
    }
}

/// Where a mark of `side` goes in a square cell.
fn square_in(cell: i32, side: i32) -> Rect {
    uui_scene::shape::square([0, 0, cell, cell], side)
}

#[test]
fn the_dot_of_a_radio_has_the_centre_of_its_ring() {
    // the smooth border pixels too, that a bounding box does not see; disabled,
    // because its face has no gradient to weigh more on one side
    let mut style = XpLike::modern();
    for k in SCALES {
        style.set_scale(k);
        let side = k.px(13);
        let (off, on) = [State::DISABLED, State::DISABLED.with(State::CHECKED)].map(|s| part_shot(&style, Part::RadioButton, (side, side), s, BACK)).into();
        let (x, y) = weight_centre(&off, &on).unwrap();
        let middle = (2 * MARGIN + side) * 32;
        assert_eq!((x, y), (middle, middle), "{k:?}");
    }
}

#[test]
fn state_does_not_move_a_mark() {
    for mut style in themes() {
        for k in SCALES {
            style.set_scale(k);
            let side = k.px(13);
            let ink = if style.name().starts_with("XP") { XP_PALETTE.blue_600 } else { 0x00FF_FFFF };
            let of = |s: State| extent(&part_shot(&*style, Part::RadioButton, (side, side), s.with(State::CHECKED), BACK), |c| c == ink);
            assert!(of(State::NONE).is_some() && of(State::NONE) == of(State::HOT) && of(State::NONE) == of(State::FOCUSED));
        }
    }
}

#[test]
fn a_part_painted_in_tiles_is_the_same_at_every_scale() {
    for mut style in themes().into_iter().chain([Box::new(SevenLike::new(Glass::Translucent)) as Box<dyn Style>]) {
        for k in [SCALES[1], SCALES[2], SCALES[6]] {
            style.set_scale(k);
            let style = &*style;
            assert_tiles_equal((960, 900), (71, 53), &format!("{} at {k:?}", style.name()), |t| {
                let caption = style.caption().scaled(k);
                let back = Part::Common(Common::WindowBack { caption: caption.height, border: caption.border });
                style.draw(t, back, [600, 10, 950, 300], State::ACTIVE, style.default_colors());
                for (i, part) in (0..).zip(every_part()) {
                    let (x, y) = (i % 11 * 86 + 4, i / 11 * 70 + 4);
                    if y < 830 && (x < 520 || y > 300) {
                        style.draw(t, part, [x, y, x + 77, y + 61], State::FOCUSED.with(State::ACTIVE), style.default_colors());
                    }
                }
            });
        }
    }
}

/// Paints `part` before and after a token changes and says whether it shows.
fn shows(style: &mut dyn Style, token: Token, value: Value, part: Part, s: State) -> bool {
    let size = (60, 24);
    let before = part_shot(style, part, size, s, BACK);
    assert!(style.set_token(&token.name(), Some(value)), "{}", token.name());
    let after = part_shot(style, part, size, s, BACK);
    style.set_token(&token.name(), None);
    assert_eq!(part_shot(style, part, size, s, BACK), before, "{} is undone", token.name());
    before != after
}

#[test]
fn every_corner_token_changes_its_part() {
    use Common as C;
    for mut style in themes() {
        for corner in Corner::ALL {
            let (part, s) = match corner {
                Corner::Button => (Part::PushButton, State::NONE),
                Corner::IconButton => (Part::Common(C::IconButton(IconButtonKind::Outlined)), State::NONE),
                Corner::Fab => (Part::Common(C::Fab), State::NONE),
                Corner::Field => (Part::Common(C::Field { kind: FieldKind::Outlined, notch: None }), State::NONE),
                Corner::Chip => (Part::Common(C::Chip), State::NONE),
                Corner::Segment => (Part::Common(C::Segment(Place::Only)), State::NONE),
                Corner::Check => (Part::CheckBox, State::NONE),
                Corner::Card => (Part::Common(C::Card(CardKind::Filled)), State::NONE),
                Corner::Dialog => (Part::Common(C::Dialog { foot: 0 }), State::NONE),
                Corner::Menu => (Part::MenuPopup, State::NONE),
                Corner::MenuItem => (Part::MenuItem, State::SELECTED),
                Corner::Row => (Part::Common(C::ListRow), State::SELECTED),
                Corner::SideItem => (Part::Common(C::SideItem), State::SELECTED),
                Corner::Tooltip => (Part::Common(C::Tooltip), State::NONE),
                Corner::Snackbar => (Part::Common(C::Snackbar), State::NONE),
                other => panic!("{other:?} is not tested"),
            };
            assert!(shows(&mut *style, Token::Corner(*corner), Value::Px(9), part, s), "{} {corner:?}", style.name());
        }
    }
}

#[test]
fn colour_tokens_change_the_drawing() {
    use Common as C;
    let red = Value::Color(0x00C0_2020);
    let field = Part::Common(C::Field { kind: FieldKind::Outlined, notch: None });
    for mut style in themes() {
        for (role, part, s) in [
            (ColorRole::Accent, Part::CheckBox, State::CHECKED),
            (ColorRole::Accent, Part::MenuItem, State::SELECTED),
            (ColorRole::Accent, Part::Common(C::ListRow), State::SELECTED),
            (ColorRole::Selection, Part::Common(C::ListRow), State::SELECTED),
            (ColorRole::Window, Part::DialogFace, State::NONE),
            (ColorRole::View, field, State::NONE),
            (ColorRole::Error, field, State::ERROR),
            (ColorRole::Line, Part::Common(C::Divider), State::NONE),
            (ColorRole::Line, Part::MenuSeparator, State::NONE),
            (ColorRole::SideBar, Part::Common(C::SideBar), State::NONE),
        ] {
            assert!(shows(&mut *style, Token::Color(role), red, part, s), "{} {role:?} {part:?}", style.name());
        }
        style.set_token("uui.color.accent", Some(red));
        assert_eq!((style.color(ColorRole::Selection), style.color(ColorRole::Accent)), (0x00C0_2020, 0x00C0_2020), "the selection follows the accent");
        style.set_token("uui.color.on-selection", Some(Value::Color(0x0012_3456)));
        let label = |s| rgb(style.label(Part::Common(C::ListRow), s, style.default_colors()).color);
        assert_eq!((label(State::SELECTED), label(State::NONE)), (0x0012_3456, style.color(ColorRole::Text)));
    }
}

#[test]
fn effects_are_tokens_too() {
    for mut style in themes() {
        let smooth = style.effect(Effect::Smooth);
        assert!(shows(&mut *style, Token::Effect(Effect::Smooth), Value::Number(1 - smooth), Part::RadioButton, State::NONE), "{}", style.name());
        assert_eq!((style.effect(Effect::Shadow), style.effect(Effect::Ripple)), (0, 0), "none in the period");
        for part in [Part::MenuPopup, Part::Common(Common::PopupList), Part::Common(Common::Dialog { foot: 0 }), Part::Common(Common::Tooltip)] {
            assert!(shows(&mut *style, Token::Effect(Effect::Shadow), Value::Number(1), part, State::NONE));
        }
        style.set_token("uui.effect.shadow", Some(Value::Number(1)));
        for k in SCALES {
            style.set_scale(k);
            let spill = k.px(style.spill());
            let image = shot(200, 160, BACK, |t| _ = style.draw(t, Part::MenuPopup, [40, 40, 160, 120], State::NONE, style.default_colors()));
            let [x0, y0, x1, y1] = extent(&image, |c| c != BACK).unwrap();
            assert!(x0 >= 40 - spill && y0 >= 40 - spill && x1 <= 160 + spill && y1 <= 120 + spill, "inside the spill the component repaints");
            assert!(x0 < 40 && y1 > 120);
        }
    }
}

#[test]
fn size_tokens_change_the_marks() {
    let mut style = XpLike::modern();
    style.set_token("uui.size.check", Some(Value::Px(20)));
    assert_eq!(style.preferred(Part::CheckBox), Some((20, 20)));
    assert_eq!(style.preferred(Part::RadioButton), Some((20, 20)));
    let image = part_shot(&style, Part::CheckBox, (20, 20), State::NONE, BACK);
    assert_eq!(extent(&image, |c| c != BACK), Some([MARGIN, MARGIN, MARGIN + 20, MARGIN + 20]));
}

/// The raised card of the Windows themes from XP on has a soft shadow of its own, and the same line as the outlined one. An app can take the
/// shadow away, and then the card is still told from the others.
#[test]
fn a_raised_card_has_its_shadow() {
    let card = |s: &dyn Style, kind| shot(160, 120, 0x00FF_FFFF, |t| _ = s.draw(t, Part::Common(Common::Card(kind)), [30, 30, 130, 90], State::NONE, s.default_colors()));
    let styles: [Box<dyn Style>; 3] = [Box::new(XpLike::modern()), Box::new(SevenLike::new(Glass::Opaque)), Box::new(uui_theme_era::Classic::w10())];
    for mut style in styles {
        // no farther than it says, at every scale
        assert_reach(&mut *style);
        style.set_scale(Scale::ONE);
        let (raised, flat) = (card(&*style, CardKind::Elevated), card(&*style, CardKind::Outlined));
        let below = [90, 92, 94, 96].map(|y| raised.at(80, y) & 0xFF);
        assert!(below[0] < 240 && below.is_sorted() && below[2] < 255, "{}: {below:?}", style.name());
        assert!(raised.at(80, 28) > raised.at(80, 91), "{}: more below than above", style.name());
        assert_eq!((raised.at(80, 30), raised.at(80, 60)), (flat.at(80, 30), flat.at(80, 60)), "{}", style.name());
        assert_eq!(flat.at(80, 91), 0x00FF_FFFF);
        style.set_token("uui.effect.shadow", Some(Value::Number(0)));
        assert_eq!(card(&*style, CardKind::Elevated).at(80, 91), 0x00FF_FFFF, "{}", style.name());
    }
}
