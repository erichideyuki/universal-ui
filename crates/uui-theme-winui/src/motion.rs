// SPDX-License-Identifier: MPL-2.0 AND MIT
//
// The times and the curves tagged with a file name are ported from WinUI 3
// (github.com/microsoft/microsoft-ui-xaml, tag winui3/release/2.7.2, commit
// 1b5b1a0ccc05ce5c8b5931dc303666975b57f498),
// Copyright (c) Microsoft Corporation. All rights reserved. MIT License: the
// whole text is in `resources.rs` and in `ORIGEM.md`.

//! How long each thing takes and along which curve, tagged as in [`crate::measures`], and:
//!
//! - `[theme]`: a "theme animation" of the system, whose numbers WinUI asks of Windows with
//!   `GetThemeAnimationTransform`; measured on this host with that public function (`ORIGEM.md`).
//!
//! What WinUI changes at once answers `None`: the colours of a check box, of a field, of a menu or of a row.

use uui_theme::{Animation, CardKind, Change, Common, Distance, Grow, Mark, Move, ONE, Part, Passage, ScrollPart, State, TabTurn};

/// `ControlNormalAnimationDuration`. `[Common_themeresources_any]`
pub const NORMAL: u32 = 250;
/// `ControlFastAnimationDuration`. `[Common_themeresources_any]`
pub const FAST: u32 = 167;
/// `ControlFasterAnimationDuration`, and the `BrushTransition` of the buttons. `[Common_themeresources_any]` `[Button]`
pub const FASTER: u32 = 83;
/// `ControlFastOutSlowInKeySpline`. `[Common_themeresources_any]`
pub const SPLINE: [i32; 4] = [0, 0, 0, 1000];
/// The curve of what changes place. `[theme]` `[SplitView]` `[TeachingTip]`
pub const GLIDE: [i32; 4] = [100, 900, 200, 1000];
/// `RepositionThemeAnimation`: the knob of a switch, the end of a progress bar. `[theme]`
pub const REPOSITION: u32 = 367;

/// The mark of a check box is drawn, 19 frames of 60 a second, and goes from its start, 4 frames.
/// `[AnimatedIcon/AnimatedVisuals/AnimatedAcceptVisualSource.cpp]`
pub const CHECK: (Move, Move) = (Move::bezier(317, [550, 0, 0, 1000]), Move::linear(67));
/// The arrow of a branch turns, 9 frames. `[AnimatedIcon/AnimatedVisuals/AnimatedChevronRightDownSmallVisualSource.cpp]`
pub const TURN: Move = Move::bezier(150, [167, 167, 0, 1000]);
/// The arrow of a list that drops: down in 9 frames, up past its place in 5 and back in 14, as shares of the way that say
/// where it is in [`bob`]. `[AnimatedIcon/AnimatedVisuals/AnimatedChevronDownSmallVisualSource.cpp]`
pub const BOB: Move = Move::path(467, &[[54, -167, 209, -1000, 321, -1000], [419, -1000, 455, 500, 500, 500], [675, 500, 500, 1000, 1000, 1000]]);
/// How far that arrow goes down and up, in sixteenths of a pixel: 7.5 and 3 in a glyph of 48, which is 12 here. The same file.
pub const BOB_REACH: (i32, i32) = (30, 12);

/// The mark of the chosen item: it stretches to the next one in a third of 600 ms, and then its end comes along.
/// `[NavigationView/NavigationView.cpp: PlayIndicatorAnimations]`
pub const STRETCH: (Move, Move) = (Move::bezier(200, [900, 100, 1000, 200]), Move::bezier(400, GLIDE).after(200));
/// The same for the middle of the mark, where the items are not all of one size and it only slides.
pub const CROSS: Move = Move::path(600, &[[300, 50, 333, 100, 333, 500], [400, 950, 467, 1000, 1000, 1000]]);

/// Where in its turn the busy bar is at time 0, in 1/65536: what stands still, without movement, has something of it in sight.
pub(crate) const BUSY_BAR: u16 = 64113;
/// The same for the busy ring, and the angle it starts from.
pub(crate) const BUSY_RING: (u16, i32) = (1399, 52209);

/// The scroll bar opens and closes: how long it waits for each. `[ScrollBar: ScrollBarExpandBeginTime, ScrollBarContractBeginTime]`
pub const SCROLL_WAIT: (u32, u32) = (400, 500);

/// The body of an expander. `[Expander/Expander.xaml]`
pub const UNFOLD: (Move, Move) = (Move::bezier(333, SPLINE), Move::bezier(167, [1000, 1000, 0, 1000]));
/// A pane over the contents. `[SplitView]`
pub const PANE: (Move, Move) = (Move::bezier(350, GLIDE), Move::bezier(120, GLIDE));

/// The page of an item on top comes from the side of that item: the one before goes in 150 ms, and is gone, and then the new one
/// comes in 300. `[NavigationView/NavigationView.cpp: CreateNavigationTransitionInfo]`
/// `[../../dxaml/phone/lib/ThemeTransitions.cpp: SlideNavigationTransitionInfo::CreateStoryboards]`
pub const PAGE: (Move, Move) = (Move::bezier(300, GLIDE).after(150), Move::bezier(150, [700, 0, 1000, 500]));
/// How far the one before goes, and from how far the new one comes. The same function.
pub const PAGE_TURN: TabTurn = TabTurn { go: Distance::Px(150), come: Distance::Px(200), fades: false, covers: false };

const fn way(both: (Move, Move), on: bool) -> Move {
    if on { both.0 } else { both.1 }
}

/// Where the arrow of [`BOB`] is, in sixteenths of a pixel below its place, along the way of [`BOB`].
pub(crate) fn bob(way: i32) -> i32 {
    let way = i64::from(way);
    let one = i64::from(ONE);
    if way < 0 { (-way * i64::from(BOB_REACH.0) / one) as i32 } else { (-4 * way * (one - way) / one * i64::from(BOB_REACH.1) / one) as i32 }
}

/// The parts with a `BrushTransition` in their template: those of the buttons, `[Button]` `[ToggleButton]` `[HyperlinkButton]`
/// `[AppBarButton]`, and what is drawn as one of them here.
fn is_button(part: Part) -> bool {
    matches!(
        part,
        Part::PushButton | Part::Common(Common::Button(_) | Common::IconButton(_) | Common::Fab | Common::Chip | Common::NavButton | Common::TaskPaneHeader)
    )
}

pub(crate) fn moves(change: Change) -> Option<Move> {
    let Change { animation, part, state, on } = change;
    if state == State::NONE {
        return asked(animation, part, on);
    }
    if animation == Animation::Shape {
        return shape(part, state, on);
    }
    const COLOURS: State = State::HOT.with(State::PUSHED).with(State::DISABLED).with(State::CHECKED);
    match part {
        _ if is_button(part) => COLOURS.with(State::SELECTED).with(State::OPEN).has(state).then_some(Move::linear(FASTER)),
        Part::Common(Common::Switch { .. }) => COLOURS.has(state).then_some(Move::linear(FASTER)),
        Part::CheckBox if state == State::CHECKED => Some(way(CHECK, on)),
        // the opacity of the mark: ../../dxaml/xcp/dxaml/lib/ListViewBaseItemPresenter_Partial.cpp
        Part::Common(Common::ListRow) if state == State::SELECTED => Some(Move::linear(FASTER)),
        // `ComboBoxItemScaleAnimationDuration`; the one before is gone at once [SelectorBar/SelectorBar.xaml]
        Part::Common(Common::Segment(_)) if state == State::SELECTED || state == State::CHECKED => on.then_some(Move::bezier(FAST, SPLINE)),
        Part::Common(Common::TreeToggle) if state == State::OPEN => Some(TURN),
        // its feet are square while there is some of the body
        Part::Common(Common::ExpanderHeader) if state == State::OPEN => Some(way(UNFOLD, on)),
        // `ScrollBarOpacityChangeDuration`
        Part::Scroll { part: ScrollPart::Track, .. } if state == State::NEAR => Some(Move::linear(FASTER).after(if on { SCROLL_WAIT.0 } else { SCROLL_WAIT.1 })),
        _ => None,
    }
}

/// What changes its size or its place with the state.
fn shape(part: Part, state: State, on: bool) -> Option<Move> {
    let (hot, pushed) = (state == State::HOT, state == State::PUSHED);
    // WinUI gives the way back only in the slider; the dot of a radio button takes the same [ours]
    let grows = Some(Move::bezier(if on || pushed { NORMAL } else { FAST }, SPLINE));
    match part {
        Part::RadioButton | Part::Common(Common::SliderThumb) if hot || pushed => grows,
        Part::Common(Common::Switch { .. }) if hot || pushed => Some(Move::bezier(FASTER, SPLINE)),
        // ../../dxaml/xcp/dxaml/lib/ListViewBaseItemPresenter_Partial.cpp
        Part::Common(Common::ListRow) if state == State::SELECTED => on.then_some(Move::bezier(FAST, [167, 167, 0, 1000])),
        // the mark is shorter while pressed: the same file, and `ComboBoxItemScaleAnimationDuration`
        Part::Common(Common::ListRow) | Part::MenuItem if pushed => Some(Move::bezier(FAST, SPLINE)),
        // all of it as the list opens: held down it is at its place here [ours]
        Part::DropButton if pushed => on.then_some(BOB),
        // `ScrollBarExpandDuration`, `ScrollBarContractDuration`
        Part::Scroll { part: ScrollPart::Thumb, .. } if state == State::NEAR => Some(Move::bezier(FAST, SPLINE).after(if on { SCROLL_WAIT.0 } else { SCROLL_WAIT.1 })),
        // one that is dragged does not wait [ours]
        Part::Scroll { part: ScrollPart::Thumb, .. } if pushed => on.then_some(Move::bezier(FAST, SPLINE)),
        _ => None,
    }
}

/// What a component moves by itself: the table in `docs/motion.md`.
fn asked(animation: Animation, part: Part, on: bool) -> Option<Move> {
    let Part::Common(common) = part else {
        // `ScrollPresenter.h` gives 5 ms to each pixel, and here every way takes the same: that of 50 [ours]
        return (animation == Animation::Scroll).then_some(Move::bezier(NORMAL, SPLINE));
    };
    match (animation, common) {
        (Animation::Toggle, Common::Switch { .. }) => Some(Move::bezier(REPOSITION, GLIDE)),
        (Animation::Selection, Common::Mark(Mark::Side | Mark::Rail | Mark::RibbonTab)) => Some(way(STRETCH, on)),
        (Animation::Selection, Common::Mark(Mark::Navigation)) => Some(CROSS),
        (Animation::Selection, Common::Ribbon { .. }) => Some(way(PAGE, on)),
        (Animation::Progress, Common::Progress { .. }) => Some(Move::bezier(REPOSITION, GLIDE)),
        // 2 seconds for a whole turn, and one that goes back is there at once; every step takes the time of a tenth [ours]
        // [ProgressRing/ProgressRing.cpp]
        (Animation::Progress, Common::ProgressRing { .. }) => on.then_some(Move::linear(200)),
        // the line of an error is there at once in WinUI
        (Animation::Expand, Common::Field { .. } | Common::Select { .. } | Common::Combo { .. }) => None,
        (Animation::Expand, Common::SideBar) => Some(way(PANE, on)),
        // what is beside something that comes or goes [ours]
        (Animation::Expand, Common::Chip) => Some(Move::bezier(REPOSITION, GLIDE)),
        // also the rows of a branch and the groups of a task pane [ours]
        (Animation::Expand, _) => Some(way(UNFOLD, on)),
        // from `CalendarView`: what comes, when it goes from years to months, takes from 150 to 500 [ours, for a month]
        (Animation::Scroll, Common::CalendarDay) => Some(Move::bezier(350, SPLINE)),
        _ => None,
    }
}

/// How layers come and go. Paths are under `../../dxaml/xcp/dxaml/lib`.
pub(crate) fn passage(part: Part, on: bool) -> Passage {
    let quick = Some(Move::linear(FASTER));
    let grow = |how, from| Some(Grow { how, from, container: true, carries: false, beside: from });
    // the items come with the edge, and a menu of a menu starts with a third: MenuFlyoutSubItem_Partial.cpp
    let menu = |how| Some(Grow { how, from: 500, container: true, carries: true, beside: 330 });
    // both ways from the current value, and the items stay where they are. There it is only a clip; the border and the shadow come along
    // with it here, for a shadow cut straight looks broken [ours]
    let list = |how| Some(Grow { how, from: 500, container: true, carries: false, beside: 500 });
    match part {
        // MenuPopupThemeTransition_Partial.h, LayoutTransition_partial.cpp; half of it is there at the start: MenuFlyout_Partial.cpp
        Part::MenuPopup if on => Passage { grow: menu(Move::bezier(NORMAL, SPLINE)), ..Passage::NONE },
        Part::MenuPopup => Passage { fade: quick, ..Passage::NONE },
        // SplitOpenThemeAnimation_Partial.h, SplitCloseThemeAnimation_Partial.h, ThemeAnimations.cpp
        Part::Common(Common::PopupList) if on => Passage { grow: list(Move::bezier(NORMAL, SPLINE)), ..Passage::NONE },
        Part::Common(Common::PopupList) => Passage { grow: list(Move::bezier(FAST, SPLINE)), fade: Some(Move::linear(FASTER).after(FAST - FASTER)), ..Passage::NONE },
        // `PopupThemeTransition`, 50 from its place [theme], FlyoutBase_partial.cpp
        Part::Common(Common::Card(CardKind::Elevated)) if on => {
            Passage { fade: Some(Move::linear(FASTER).after(FASTER)), slide: Some((Move::bezier(REPOSITION, GLIDE), Distance::Px(50))), ..Passage::NONE }
        }
        Part::Common(Common::Card(CardKind::Elevated)) => Passage { fade: quick, ..Passage::NONE },
        // ContentDialogOpenCloseThemeTransition_Partial.h; it goes from 1.05 of its size too, which is not here
        Part::Common(Common::Dialog { .. }) => Passage { fade: quick, scrim: quick, ..Passage::NONE },
        // the scale from 20 pixels of `TeachingTip/TeachingTip.cpp`, only in height, for one of 48; the fade is [ours]
        Part::Common(Common::Snackbar) if on => Passage { grow: grow(Move::bezier(300, GLIDE), 417), fade: quick, ..Passage::NONE },
        Part::Common(Common::Snackbar) => {
            Passage { grow: grow(Move::bezier(200, [700, 0, 1000, 500]), 417), fade: Some(Move::linear(FASTER).after(200 - FASTER)), ..Passage::NONE }
        }
        Part::Common(Common::SideBar) => {
            let how = way(PANE, on);
            Passage { slide: Some((how, Distance::Share(1000))), scrim: Some(how), ..Passage::NONE }
        }
        // `FadeInThemeAnimation`, `FadeOutThemeAnimation` [theme] [ToolTip]
        Part::Common(Common::Tooltip) => Passage { fade: Some(Move::linear(FAST)), ..Passage::NONE },
        _ => Passage::NONE,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_arrow_goes_down_up_and_back() {
        let at = |ms| bob(BOB.at(ms));
        assert_eq!((at(0), at(BOB.length())), (0, 0));
        assert!((at(150) - BOB_REACH.0).abs() <= 1 && (at(234) + BOB_REACH.1).abs() <= 1, "{} {}", at(150), at(234));
        let mut last = 0;
        for ms in 0..=BOB.length() {
            assert!((at(ms) - last).abs() <= 3, "a jump at {ms}: {last} to {}", at(ms));
            last = at(ms);
        }
    }

    #[test]
    fn the_mark_covers_both_items_in_the_middle() {
        let (front, back) = STRETCH;
        assert_eq!(front.at(200), ONE);
        assert!(back.at(200) < ONE / 1000);
        assert_eq!(back.length(), 600);
    }
}
