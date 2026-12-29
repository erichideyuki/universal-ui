// SPDX-License-Identifier: MPL-2.0

//! How things move. Every time and every curve here is ours: Apple publishes
//! none, and none was measured. What moves, and how little, follows the Human
//! Interface Guidelines, Motion (read 2026-12-23): brief and precise feedback,
//! no motion added to what happens all the time, and nobody waits for it. So
//! what answers the hand is there at once, and only goes away little by little;
//! menus and rows do not move at all when they come.

use uui_theme::{Animation, CardKind, Change, Common, Distance, Move, Part, Passage, ScrollPart, State, TabTurn};

/// Fast at the start, and slow at the end.
const OUT: [i32; 4] = [200, 600, 300, 1000];
/// Slow at both ends.
const IN_OUT: [i32; 4] = [400, 0, 300, 1000];

/// A face that is let go, or that the pointer leaves.
pub const RELEASE: Move = Move::bezier(160, OUT);
/// A face the pointer gets to.
pub const HOVER: Move = Move::linear(80);
/// The focus ring appears.
pub const FOCUS: Move = Move::bezier(150, OUT);
/// The mark of a check box or a radio button.
pub const MARK: Move = Move::bezier(120, OUT);
/// The thumb of a switch.
pub const SWITCH: Move = Move::bezier(200, IN_OUT);
/// The pill of the chosen tab or segment.
pub const PILL: Move = Move::bezier(220, IN_OUT);
/// The groups of another tab of a ribbon: a cross-fade, the default of a tab view controller (AppKit,
/// `NSTabViewController.transitionOptions`, read 2026-12-29). It gives no time: this is that of the pill.
pub const CROSSFADE: Move = PILL;
/// They fade where they are.
pub const CROSSFADE_TURN: TabTurn = TabTurn { fades: true, ..TabTurn::NONE };
/// A disclosure triangle, and what it opens.
pub const EXPAND: Move = Move::bezier(200, IN_OUT);
/// The thumb of a scroll bar.
pub const SCROLL: Move = Move::bezier(150, OUT);
/// A bar that gets to its value.
pub const PROGRESS: Move = Move::bezier(200, OUT);
/// A menu that goes.
pub const MENU_CLOSE: Move = Move::bezier(150, OUT);
/// A popover or a tip.
pub const SMALL: (Move, Move) = (Move::bezier(120, OUT), Move::bezier(150, OUT));
/// A sheet, and what is dimmed behind it.
pub const SHEET: (Move, Move) = (Move::bezier(240, OUT), Move::bezier(160, OUT));
/// How far a sheet comes down, towards the title bar.
pub const SHEET_FALL: i32 = 24;
/// A side bar over the window, and a message at its foot.
pub const SIDE: (Move, Move) = (Move::bezier(250, OUT), Move::bezier(200, IN_OUT));

/// It has a face that the pointer changes, and the focus ring around it.
fn is_control(part: Part) -> bool {
    use Common::{Button, Chip, Fab, IconButton, JoinedButton, NavButton, SliderThumb, Switch};
    matches!(
        part,
        Part::PushButton | Part::CheckBox | Part::RadioButton | Part::Common(Button(_) | JoinedButton { .. } | IconButton(_) | Fab | Chip | NavButton | Switch { .. } | SliderThumb)
    )
}

pub(crate) fn moves(change: Change) -> Option<Move> {
    let Change { animation, part, state, on } = change;
    if state == State::NONE {
        return Some(match (animation, part) {
            (Animation::Toggle, Part::Common(Common::Switch { .. })) => SWITCH,
            (Animation::Toggle, _) => MARK,
            (Animation::Selection, Part::Common(Common::Mark(_))) => PILL,
            (Animation::Selection, Part::Common(Common::Ribbon { .. })) => CROSSFADE,
            (Animation::Expand, _) => EXPAND,
            (Animation::Scroll, _) => SCROLL,
            (_, Part::Common(Common::SliderThumb | Common::SliderTrack { .. })) | (Animation::Progress, _) => PROGRESS,
            _ => return None,
        });
    }
    if animation == Animation::Shape {
        return None;
    }
    match (state, part) {
        // the line between two segments comes back as the pill leaves
        (State::SELECTED, Part::Common(Common::Segment(_))) => (!on).then_some(PILL),
        (State::CHECKED | State::MIXED, Part::CheckBox | Part::RadioButton) => Some(MARK),
        (State::OPEN, Part::Common(Common::TreeToggle | Common::ExpanderHeader)) => Some(EXPAND),
        (State::HOT | State::PUSHED, Part::Scroll { part: ScrollPart::Thumb, .. }) => Some(SCROLL),
        // the hand is answered at once
        (State::PUSHED, _) if is_control(part) => (!on).then_some(RELEASE),
        (State::HOT, _) if is_control(part) => Some(if on { HOVER } else { RELEASE }),
        (State::FOCUSED, Part::FieldFrame | Part::Common(Common::Field { .. } | Common::Breadcrumb | Common::Card(_))) => on.then_some(FOCUS),
        // the ring goes at once: two of them would be seen as the focus moves on
        (State::FOCUSED, _) if is_control(part) => on.then_some(FOCUS),
        _ => None,
    }
}

pub(crate) fn passage(part: Part, on: bool) -> Passage {
    let of = |(come, go): (Move, Move)| Some(if on { come } else { go });
    match part {
        // there at once: a menu is opened all the time
        Part::MenuPopup | Part::Common(Common::PopupList) => Passage { fade: (!on).then_some(MENU_CLOSE), ..Passage::NONE },
        Part::Common(Common::Tooltip | Common::Card(CardKind::Elevated)) => Passage { fade: of(SMALL), ..Passage::NONE },
        Part::Common(Common::Dialog { .. }) => {
            Passage { fade: of(SHEET), slide: of(SHEET).map(|how| (how, Distance::Px(SHEET_FALL))), scrim: of(SHEET), ..Passage::NONE }
        }
        Part::Common(Common::SideBar) => Passage { slide: of(SIDE).map(|how| (how, Distance::Share(1000))), scrim: of(SIDE), ..Passage::NONE },
        Part::Common(Common::Snackbar) => Passage { fade: of(SIDE), slide: of(SIDE).map(|how| (how, Distance::Share(500))), ..Passage::NONE },
        _ => Passage::NONE,
    }
}
