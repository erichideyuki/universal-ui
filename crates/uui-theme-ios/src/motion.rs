// SPDX-License-Identifier: MPL-2.0 AND BSD-3-Clause

// The times, the curves and the springs of this file are ported from Flutter
// (https://github.com/flutter/flutter, packages/flutter/lib/src, commit
// 6fb584fd1c06fd404b02b659dc5f9917d103db68):
//
// Copyright 2014 The Flutter Authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the ORIGEM.md of this crate (BSD-3-Clause).

//! How things move: the times of Flutter's Cupertino library, with the Dart
//! file of each. What that library changes at once changes at once here too,
//! unless a line says "ours".

use uui_theme::{Animation, CardKind, Change, Common, Distance, Grow, Move, Part, Passage, ScrollPart, State, TabTurn};

/// curves.dart, `Curves.ease`.
const EASE: [i32; 4] = [250, 100, 250, 1000];
/// curves.dart, `Curves.easeIn`.
const EASE_IN: [i32; 4] = [420, 0, 1000, 1000];
/// curves.dart, `Curves.easeInOut`.
const EASE_IN_OUT: [i32; 4] = [420, 0, 580, 1000];
/// curves.dart, `Curves.fastOutSlowIn`.
const FAST_OUT_SLOW_IN: [i32; 4] = [400, 0, 200, 1000];

/// button.dart: `kFadeOutDuration` along `easeInOutCubicEmphasized`, and then
/// the `decelerate` of the opacity. The two in one are these cubics, fitted by
/// us, never more than 0.012 away.
pub const PRESS: Move = Move::path(120, &[[30, 0, 60, 38, 90, 141], [116, 229, 141, 330, 167, 640], [181, 815, 196, 862, 210, 894], [240, 962, 270, 965, 300, 975], [367, 997, 433, 996, 500, 998], [667, 1002, 833, 1000, 1000, 1000]]);
/// button.dart: `kFadeInDuration` along `easeOutCubic`, and the same
/// `decelerate`; within 0.002.
pub const RELEASE: Move = Move::path(180, &[[40, 0, 80, 41, 120, 107], [180, 205, 240, 345, 300, 459], [383, 619, 467, 738, 550, 818], [700, 963, 850, 1000, 1000, 1000]]);
/// switch.dart, `initState`: the thumb and the colour of the track.
pub const SWITCH: Move = Move::bezier(200, EASE);
/// switch.dart, `initState`, with the curve of toggleable.dart: the thumb gets
/// longer, and round again.
pub const THUMB: Move = Move::bezier(300, FAST_OUT_SLOW_IN);
/// toggleable.dart, `_kToggleDuration` and the curve of `position`. The check
/// box and the radio button of the original keep this time and do not show it:
/// that the mark fades is ours.
pub const MARK: Move = Move::bezier(200, EASE_IN);
/// sliding_segmented_control.dart, `_kThumbSpringAnimationSimulation`: the
/// damping of 44.8799 is the critical one.
pub const SEGMENT: Move = Move::spring(1000, 504);
/// sliding_segmented_control.dart, `_kOpacityAnimationDuration`.
pub const SEGMENT_PRESS: Move = Move::bezier(470, EASE);
/// sliding_segmented_control.dart, `_kSpringAnimationDuration` along `ease`: the
/// line between two segments comes back. It goes at once, under the thumb.
pub const SEGMENT_LINE: Move = Move::bezier(412, EASE);
/// expansion_tile.dart, `_kAnimationDuration`.
pub const EXPAND: Move = Move::bezier(250, EASE_IN_OUT);
/// scrollbar.dart, `_kScrollbarResizeDuration`.
pub const SCROLL_THUMB: Move = Move::linear(100);
/// scrollbar.dart, `_kScrollbarFadeDuration`, with the curve of
/// widgets/scrollbar.dart. It goes `_kScrollbarTimeToFade` after it is let be.
pub const SCROLL_FADE: (Move, Move) = (Move::bezier(250, FAST_OUT_SLOW_IN), Move::bezier(250, FAST_OUT_SLOW_IN).after(1200));
/// widgets/scrollbar.dart, a press on the track.
pub const SCROLL_PAGE: Move = Move::bezier(100, EASE_IN_OUT);
/// slider.dart, `_kDiscreteTransitionDuration`: a value that is not dragged.
pub const SLIDE: Move = Move::bezier(500, FAST_OUT_SLOW_IN);
/// route.dart, `_kStandardSpring`: dialogs, action sheets and what dims behind
/// them. It is critically damped, and over in 404 ms.
pub const SHEET: Move = Move::spring(1000, 522);
/// menu_anchor.dart, `forwardSpring` (337 ms, bounce 0.2) up to where it first
/// gets to the end, and the `easeIn` of the opacity over it. Past that the
/// original grows a little more and comes back; a surface here is never larger
/// than its place. Fitted by us, within 0.008.
pub const MENU_OPEN: (Move, Move) = (
    Move::path(223, &[[83, 0, 167, 161, 250, 308], [350, 485, 450, 650, 550, 759], [700, 923, 850, 978, 1000, 1000]]),
    Move::path(223, &[[83, 0, 167, 21, 250, 136], [333, 251, 417, 420, 500, 556], [583, 692, 667, 799, 750, 870], [833, 941, 917, 979, 1000, 1000]]),
);
/// menu_anchor.dart, `reverseSpring` (409 ms, no bounce), up to where nothing
/// of the opacity is left. Fitted by us, within 0.006.
pub const MENU_CLOSE: (Move, Move) = (
    Move::path(350, &[[67, 0, 133, 165, 200, 301], [300, 504, 400, 671, 500, 772], [667, 941, 833, 977, 1000, 1000]]),
    Move::path(350, &[[50, 0, 100, 161, 150, 300], [217, 484, 283, 647, 350, 749], [433, 876, 517, 928, 600, 956], [733, 1002, 867, 998, 1000, 1000]]),
);
/// route.dart, `CupertinoPageTransition`: the page in front, `kTransitionDuration` along `fastEaseInToSlowEaseOut`, which is the same
/// when it goes; and the one behind it, along `linearToEaseOut`. A tab bar of the original changes at once: that the groups of a ribbon
/// go as pages is ours.
pub const PAGE: (Move, Move) = (Move::path(500, &[[56, 24, 108, 308, 198, 541], [366, 1000, 546, 989, 1000, 1000]]), Move::bezier(500, [350, 910, 330, 970]));
/// route.dart, `_kRightMiddleTween` and `_kMiddleLeftTween`. The shadow at the edge of the page in front, of 4 in 255, is left out.
pub const PAGE_TURN: TabTurn = TabTurn { go: Distance::Share(333), come: Distance::Share(1000), fades: false, covers: true };
/// Ours: the bar of the original is where its value is.
pub const PROGRESS: Move = Move::bezier(250, EASE_IN_OUT);
/// Ours: a small surface with no counterpart in the original.
pub const SMALL: Move = Move::linear(150);

/// A press fades it, as a button of the original; what is not a button there
/// is ours.
fn presses(part: Part) -> bool {
    matches!(
        part,
        Part::PushButton
            | Part::DropButton
            | Part::CheckBox
            | Part::RadioButton
            | Part::CaptionButton(_)
            | Part::Common(
                Common::Button(_)
                    | Common::IconButton(_)
                    | Common::Fab
                    | Common::Chip
                    | Common::NavButton
                    | Common::CaptionButton(..)
                    | Common::Switch { .. }
                    | Common::SliderThumb
            )
    )
}

/// A row, an item or a day: dark at once under the finger, as in
/// list_tile.dart, and it fades when it is let go, which is ours.
fn is_row(part: Part) -> bool {
    use Common::{BreadcrumbSegment, CalendarDay, Card, ColumnHeader, ListRow, NavigationItem, RailItem, SideItem, TaskPaneHeader};
    matches!(part, Part::Common(ListRow | SideItem | RailItem | NavigationItem | CalendarDay | Card(_) | ColumnHeader(_) | BreadcrumbSegment | TaskPaneHeader))
}

pub(crate) fn moves(change: Change) -> Option<Move> {
    let Change { animation, part, state, on } = change;
    if state == State::NONE {
        return Some(match (animation, part) {
            (Animation::Toggle, Part::Common(Common::Switch { .. })) => SWITCH,
            (Animation::Toggle, _) => MARK,
            // the thumb under the chosen one
            (Animation::Selection, Part::Common(Common::Mark(_))) => SEGMENT,
            // the page in front, and the one behind it
            (Animation::Selection, Part::Common(Common::Ribbon { .. })) => if on { PAGE.0 } else { PAGE.1 },
            (Animation::Expand, _) => EXPAND,
            // ours: a month goes by in the time of what unfolds
            (Animation::Scroll, Part::Common(Common::CalendarDay)) => EXPAND,
            (Animation::Scroll, _) => SCROLL_PAGE,
            (_, Part::Common(Common::SliderThumb | Common::SliderTrack { .. })) => SLIDE,
            (Animation::Progress, _) => PROGRESS,
            _ => return None,
        });
    }
    match (state, part) {
        (State::PUSHED, Part::Common(Common::Switch { .. })) if animation == Animation::Shape => Some(THUMB),
        (State::HOT | State::PUSHED, Part::Scroll { part: ScrollPart::Thumb, .. }) => (animation == Animation::Shape).then_some(SCROLL_THUMB),
        // the thumb is smaller under the finger, and grows back when it is let go
        (State::PUSHED, Part::Common(Common::Mark(_))) if animation == Animation::Shape => Some(SEGMENT),
        _ if animation == Animation::Shape => None,
        (State::PUSHED, Part::Common(Common::Segment(_) | Common::Tab(_))) => Some(SEGMENT_PRESS),
        (State::SELECTED | State::AFTER_SELECTED, Part::Common(Common::Segment(_) | Common::Tab(_))) => (!on).then_some(SEGMENT_LINE),
        (State::CHECKED | State::MIXED, Part::CheckBox | Part::RadioButton) => Some(MARK),
        (State::OPEN, Part::Common(Common::TreeToggle | Common::ExpanderHeader)) => Some(EXPAND),
        (State::PUSHED | State::HOT | State::SELECTED, _) if is_row(part) => (!on).then_some(RELEASE),
        // the original knows no pointer over a control: it has the times of a press
        (State::PUSHED | State::HOT, _) if presses(part) => Some(if on { PRESS } else { RELEASE }),
        _ => None,
    }
}

pub(crate) fn passage(part: Part, on: bool) -> Passage {
    match part {
        // the whole menu is scaled from its anchor in the original: text is not
        // scaled here, so its surface unrolls from there
        Part::MenuPopup | Part::Common(Common::PopupList | Common::Card(CardKind::Elevated)) => {
            let (size, opacity) = if on { MENU_OPEN } else { MENU_CLOSE };
            Passage { fade: Some(opacity), grow: Some(Grow { how: size, from: 0, container: true, carries: false, beside: 0 }), ..Passage::NONE }
        }
        // it also comes down from 1.3 of its size in the original
        Part::Common(Common::Dialog { .. }) => Passage { fade: Some(SHEET), scrim: Some(SHEET), ..Passage::NONE },
        // what comes from an edge does it as an action sheet
        Part::Common(Common::SideBar) => Passage { slide: Some((SHEET, Distance::Share(1000))), scrim: Some(SHEET), ..Passage::NONE },
        Part::Common(Common::Snackbar) => Passage { slide: Some((SHEET, Distance::Share(1000))), fade: Some(SHEET), ..Passage::NONE },
        Part::Common(Common::Tooltip) => Passage { fade: Some(SMALL), ..Passage::NONE },
        _ => Passage::NONE,
    }
}
