// SPDX-License-Identifier: MPL-2.0

//! A plain theme that notes the parts it is asked for.

use std::cell::RefCell;
use std::rc::Rc;

use uui_core::*;

use crate::Plain;

/// [`Plain`] with a list of the parts, rectangles and states asked for. It also
/// has what a theme may leave out: a face for a list to choose from and for the
/// frame of a list, titles of groups above them and a colour for the chevron of
/// an expander.
#[derive(Clone, Default)]
pub struct Recorder {
    base: Plain,
    /// What was painted since it was last emptied.
    pub log: Rc<RefCell<Vec<(Part, Rect, State)>>>,
}

impl Recorder {
    /// The colour of the chevron of an expander.
    pub const CHEVRON: Rgb = 0x00C0_40C0;
    /// The colour of a check mark.
    pub const CHECK: Rgb = 0x0020_9040;

    /// Rectangle and state of the painted parts that `pick` takes.
    pub fn painted(&self, pick: impl Fn(Common) -> bool) -> Vec<(Rect, State)> {
        self.log.borrow().iter().filter(|(p, ..)| matches!(p, Part::Common(c) if pick(*c))).map(|(_, r, s)| (*r, *s)).collect()
    }
}

impl Theme for Recorder {
    fn draw(&self, t: &mut dyn Target, part: Part, r: Rect, state: State, colors: &[ColorRef]) -> Drawn {
        self.log.borrow_mut().push((part, r, state));
        self.base.draw(t, part, r, state, colors)
    }
    fn content(&self, part: Part, r: Rect, state: State) -> Rect {
        self.base.content(part, r, state)
    }
    fn label(&self, part: Part, state: State, colors: &[ColorRef]) -> Label {
        if part == Part::MenuCheck { Label { color: rgb(Recorder::CHECK), emboss: None } } else { self.base.label(part, state, colors) }
    }
    fn preferred(&self, part: Part) -> Option<(i32, i32)> {
        self.base.preferred(part)
    }
    fn metric(&self, metric: Metric) -> Option<i32> {
        self.base.metric(metric)
    }
    fn default_colors(&self) -> &[ColorRef] {
        self.base.default_colors()
    }
}

impl Style for Recorder {
    fn draws(&self, part: Common) -> bool {
        matches!(part, Common::Select { .. } | Common::Combo { .. } | Common::ListFrame) || self.base.draws(part)
    }
    fn name(&self) -> &'static str {
        "Recorder"
    }
    fn tuning(&self) -> &Tuning {
        self.base.tuning()
    }
    fn tuning_mut(&mut self) -> &mut Tuning {
        self.base.tuning_mut()
    }
    fn own_corner(&self, corner: Corner) -> i32 {
        self.base.own_corner(corner)
    }
    fn own_text(&self, role: TextRole) -> TextStyle {
        self.base.own_text(role)
    }
    fn own_size(&self, size: Size) -> Option<i32> {
        self.base.own_size(size)
    }
    fn own_color(&self, role: ColorRole) -> Rgb {
        self.base.own_color(role)
    }
    fn caption(&self) -> CaptionShape {
        self.base.caption()
    }
    fn list_corner(&self) -> Corner {
        Corner::Card
    }
    fn group_title(&self) -> GroupTitle {
        GroupTitle::Above { text: TextRole::Small, indent: 5 }
    }
    fn expander_icon(&self, _: State) -> Option<Rgb> {
        Some(Recorder::CHEVRON)
    }
}
