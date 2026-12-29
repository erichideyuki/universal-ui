// SPDX-License-Identifier: MPL-2.0

//! A plain theme where everything moves, for the tests of what does.

use uui_core::*;

use crate::Plain;

/// [`Plain`] with a movement for every change. A button that is pressed is
/// rounder, so its pixels at rest are those of `Plain` only while it is not. The
/// times are all different, so that a test tells one from the other.
#[derive(Clone, Default)]
pub struct Lively(Plain);

impl Lively {
    /// How long the colours take, coming and going.
    pub const STATE: (u32, u32) = (100, 160);
    /// How long the mark of a switch takes.
    pub const TOGGLE: u32 = 200;
    /// How long the mark of what is chosen takes.
    pub const SELECTION: u32 = 240;
    /// How long something takes to unfold.
    pub const EXPAND: u32 = 300;
    /// How long a dialog takes to come and to go.
    pub const DIALOG: (u32, u32) = (280, 140);
    /// How long a menu takes to come and to go.
    pub const MENU: (u32, u32) = (180, 90);
    /// How far a dialog comes from.
    pub const RISE: i32 = 30;
}

/// The mark of what is chosen is apart in these, so it does not show in the item.
fn hidden(part: Part) -> State {
    let Part::Common(part) = part else { return State::NONE };
    match part {
        Common::Tab(_) | Common::Segment(_) | Common::SideItem | Common::RailItem | Common::NavigationItem => State::SELECTED,
        _ => State::NONE,
    }
}

impl Lively {
    /// A segment has it behind the text, the others a bar at an edge.
    fn mark(&self, t: &mut dyn Target, mark: Mark, r: Rect) {
        let thick = self.tuning().scale.px(3);
        let r = match mark {
            Mark::Segment => shape::inset(r, thick),
            Mark::Tab | Mark::Navigation => [r[0], r[3] - thick, r[2], r[3]],
            Mark::Side | Mark::Rail => [r[0], r[1], r[0] + thick, r[3]],
            Mark::RibbonTab => r,
        };
        t.fill(r, if mark == Mark::Segment { 0xFFD080 } else { 0x3060C0 });
    }
}

const EASE: [i32; 4] = [200, 0, 0, 1000];

impl Theme for Lively {
    fn draw(&self, t: &mut dyn Target, part: Part, r: Rect, state: State, _: &[ColorRef]) -> Drawn {
        match part {
            Part::Common(Common::Mark(mark)) => self.mark(t, mark, r),
            _ => self.0.paint(t, part, r, &Fade::rest(state), 6, hidden(part)),
        }
        Drawn::Done
    }
    fn content(&self, part: Part, r: Rect, state: State) -> Rect {
        self.0.content(part, r, state)
    }
    fn label(&self, part: Part, state: State, colors: &[ColorRef]) -> Label {
        self.0.label(part, state.without(hidden(part)), colors)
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

impl Style for Lively {
    fn moves(&self, change: Change) -> Option<Move> {
        Some(match change.animation {
            Animation::State => Move::linear(if change.on { Lively::STATE.0 } else { Lively::STATE.1 }),
            Animation::Toggle => Move::bezier(Lively::TOGGLE, EASE),
            // the sides behind take longer, so a mark that travels stretches
            Animation::Selection if matches!(change.part, Part::Common(Common::Mark(_))) && !change.on => Move::bezier(Lively::SELECTION + 80, EASE),
            Animation::Selection => Move::bezier(Lively::SELECTION, EASE),
            Animation::Expand => Move::bezier(Lively::EXPAND, EASE),
            Animation::Shape => Move::spring(500, 900),
            Animation::Scroll => Move::linear(120).after(40),
            _ => Move::linear(150),
        })
    }

    fn passage(&self, part: Part, on: bool) -> Passage {
        let both = |(come, go): (u32, u32)| if on { come } else { go };
        match part {
            Part::Common(Common::Dialog { .. }) => {
                let how = Move::bezier(both(Lively::DIALOG), EASE);
                Passage { fade: Some(how), slide: Some((how, Distance::Px(Lively::RISE))), grow: None, scrim: Some(Move::linear(both(Lively::DIALOG))) }
            }
            Part::MenuPopup => {
                let how = Move::bezier(both(Lively::MENU), EASE);
                Passage { fade: Some(how), grow: on.then_some(Grow { how, from: 350, container: true, carries: false, beside: 350 }), ..Passage::NONE }
            }
            Part::Common(Common::SideBar) => {
                let how = Move::bezier(both((260, 200)), EASE);
                Passage { slide: Some((how, Distance::Share(1000))), scrim: Some(how), ..Passage::NONE }
            }
            Part::Common(Common::Snackbar) => Passage { fade: Some(Move::linear(both((150, 75)))), slide: Some((Move::linear(both((150, 75))), Distance::Share(500))), ..Passage::NONE },
            _ => Passage { fade: Some(Move::linear(both((120, 60))).after(if on { 20 } else { 0 })), ..Passage::NONE },
        }
    }

    fn draw_moving(&self, t: &mut dyn Target, part: Part, r: Rect, moving: &Moving<'_>) {
        match part {
            Part::Common(Common::Mark(mark)) => self.mark(t, mark, r),
            _ => self.0.paint(t, part, r, &moving.fade, 6, hidden(part)),
        }
    }

    fn slides(&self, _: Mark) -> bool {
        true
    }

    fn draws(&self, part: Common) -> bool {
        self.0.draws(part)
    }
    fn tools(&self) -> ToolShape {
        ToolShape { tabs: RibbonTabs::Marked, turn: TabTurn { go: Distance::Px(60), come: Distance::Share(300), fades: true, covers: false }, ..self.0.tools() }
    }
    fn name(&self) -> &'static str {
        "Lively"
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
