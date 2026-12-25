// SPDX-License-Identifier: MPL-2.0

//! What `Env` keeps of the theme, against the theme itself.

use std::cell::RefCell;
use std::rc::Rc;

use uui_core::*;
use uui_testkit::{BlockText, Plain, ui};

#[test]
fn the_place_of_a_measure_is_its_number() {
    assert!(Size::ALL.iter().enumerate().all(|(i, s)| *s as usize == i));
    assert!(TextRole::ALL.iter().enumerate().all(|(i, r)| *r as usize == i));
}

/// Notes every measure when it is laid out and when it is painted.
struct Asks(Rc<RefCell<Vec<i32>>>);

fn measures(env: &Env) -> Vec<i32> {
    Size::ALL.iter().map(|s| env.size(*s)).chain(TextRole::ALL.iter().map(|r| env.line(*r))).collect()
}

impl Widget for Asks {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        assert_eq!(measures(cx.env), measures(cx.env));
        max
    }
    fn paint(&self, cx: &mut Paint<'_>) {
        *self.0.borrow_mut() = measures(cx.env);
    }
}

/// Another theme, with other measures.
fn dense() -> Box<dyn Style> {
    let mut style = Plain::default();
    for size in Size::ALL {
        let _ = style.set_token(&format!("uui.size.{}", size.name()), Some(Value::Px(style.size(*size) + 5)));
    }
    Box::new(style)
}

#[test]
fn a_measure_changes_with_the_theme_the_tokens_and_the_scale() {
    let seen = Rc::default();
    let mut ui = ui(Box::new(Plain::default()), Box::new(Plain::default()), (100, 100), Asks(Rc::clone(&seen)));
    let seen = |ui: &mut Ui| {
        uui_testkit::shot(100, 100, 0, |t| ui.paint(t));
        seen.take()
    };
    /// What the theme answers, without what is kept.
    fn told(style: &dyn Style, scale: Scale) -> Vec<i32> {
        Size::ALL.iter().map(|s| style.size(*s)).chain(TextRole::ALL.iter().map(|r| style.text(*r).line)).map(|v| scale.px(v)).collect()
    }
    let mut style: Box<dyn Style> = Box::new(Plain::default());
    let first = told(&*style, Scale::ONE);
    assert_eq!(seen(&mut ui), first);

    for (name, value) in [("uui.size.row", Some(Value::Px(41))), ("uui.text.body.line", Some(Value::Px(33))), ("uui.size.row", None)] {
        assert!(ui.set_token(name, value) && style.set_token(name, value), "{name}");
        let now = seen(&mut ui);
        assert_ne!(now, first);
        assert_eq!(now, told(&*style, Scale::ONE), "{name}");
    }
    for scale in [Scale::ratio(3, 2), Scale::ratio(5, 4), Scale::ONE] {
        ui.set_scale(scale);
        style.set_scale(scale);
        assert_eq!(seen(&mut ui), told(&*style, scale), "{scale:?}");
    }
    ui.set_styles(dense(), dense());
    assert_eq!(seen(&mut ui), told(&*dense(), Scale::ONE));
}

/// The field is there for the drawing; what is kept would be of the theme before.
#[test]
#[cfg(debug_assertions)]
#[should_panic(expected = "the theme was changed without")]
fn a_theme_put_in_the_field_is_noticed() {
    let mut env = Env::new(Box::new(Plain::default()), Box::new(Plain::default()), Box::<BlockText>::default());
    env.size(Size::Row);
    env.style = dense();
    env.size(Size::Row);
}

/// A theme with buttons only: what is chosen is a pressed one ([`nearest`]).
struct Buttons(Plain);

impl Theme for Buttons {
    fn draw(&self, t: &mut dyn Target, part: Part, r: Rect, state: State, colors: &[ColorRef]) -> Drawn {
        self.0.draw(t, part, r, state, colors)
    }
    fn content(&self, part: Part, r: Rect, state: State) -> Rect {
        self.0.content(part, r, state)
    }
    fn label(&self, part: Part, state: State, colors: &[ColorRef]) -> Label {
        self.0.label(part, state, colors)
    }
    fn preferred(&self, part: Part) -> Option<(i32, i32)> {
        self.0.preferred(part)
    }
    fn metric(&self, metric: Metric) -> Option<i32> {
        self.0.metric(metric)
    }
    fn default_colors(&self) -> &[ColorRef] {
        self.0.default_colors()
    }
}

impl Style for Buttons {
    fn draws(&self, _: Common) -> bool {
        false
    }
    fn name(&self) -> &'static str {
        "Buttons"
    }
    fn tuning(&self) -> &Tuning {
        self.0.tuning()
    }
    fn tuning_mut(&mut self) -> &mut Tuning {
        self.0.tuning_mut()
    }
    fn own_corner(&self, corner: Corner) -> i32 {
        self.0.own_corner(corner)
    }
    fn own_text(&self, role: TextRole) -> TextStyle {
        self.0.own_text(role)
    }
    fn own_size(&self, size: Size) -> Option<i32> {
        self.0.own_size(size)
    }
    fn own_color(&self, role: ColorRole) -> Rgb {
        self.0.own_color(role)
    }
    fn caption(&self) -> CaptionShape {
        self.0.caption()
    }
}

#[test]
fn a_label_is_shifted_by_the_state_that_the_theme_draws() {
    let env = |style: Box<dyn Style>| Env::new(style, Box::new(Plain::default()), Box::<BlockText>::default());
    let (own, buttons) = (env(Box::<Plain>::default()), env(Box::new(Buttons(Plain::default()))));
    let (part, r) = (Part::Common(Common::IconButton(IconButtonKind::Standard)), [10, 10, 30, 30]);
    let shifts = |state| [&own, &buttons].map(|env| env.label_shift(part, r, state));
    assert_eq!(shifts(State::NONE), [(0, 0); 2]);
    assert_eq!(shifts(State::PUSHED), [(0, 1); 2]);
    assert_eq!(shifts(State::SELECTED), [(0, 0), (0, 1)]);
}
