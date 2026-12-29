// SPDX-License-Identifier: MPL-2.0 AND Apache-2.0
//
// Which movement each component has is that of Compose Material 3 (androidx/androidx, commit 3dba9d2e, compose/material3), of material-web
// (commit 86a9ab8b) and of material-components-android (commit 3271f491), written again as tables. The licence is in ../ORIGEM.md.
// Copyright 2021-2026 The Android Open Source Project. Copyright 2021-2026 Google LLC.

//! How things move in Material: which spring or duration of `md.sys.motion` each change has.
//!
//! A spring is *spatial* for what changes place, size or shape, and may go a little past the end, or of *effects* for colours and opacities, and
//! never does. The springs are tokens: a variant of the theme that gives them other values moves in its own way with the same tables.

use uui_theme::{Animation, CardKind, Change, Common, Distance, Grow, Joint, Mark, Move, ONE, Part, Passage, ScrollPart, State, TabTurn};

use crate::Material;
use crate::tokens::T;

/// `md.sys.motion.easing.emphasized`: two cubics, one after the other.
const EMPHASIZED: &[[i32; 6]] = &[[50, 0, 133, 60, 167, 400], [208, 820, 250, 1000, 1000, 1000]];
/// `md.sys.motion.easing.emphasized.accelerate`.
const ACCELERATE: [i32; 4] = [300, 0, 800, 150];
/// `md.sys.motion.easing.standard`.
const STANDARD: [i32; 4] = [200, 0, 0, 1000];
/// `md.sys.motion.easing.legacy`: what is lit rises with it.
const LEGACY: [i32; 4] = [400, 0, 200, 1000];
/// How a value of a bar grows, and what is lit comes down.
const EVEN: [i32; 4] = [400, 0, 600, 1000];
/// `ease` and `ease-out` of a style sheet.
const EASE: [i32; 4] = [250, 100, 250, 1000];
const EASE_OUT: [i32; 4] = [0, 0, 580, 1000];

/// The page of another tab. The page of transitions calls it lateral: both slide in unison, with no fade and no parallax, and nothing
/// that bounces: side by side, all the way. The time and the curve are those of the tabs of Flutter, `kTabScrollDuration`, which is
/// `md.sys.motion.duration.medium2`, and `Curves.ease`.
pub(crate) const LATERAL_TURN: TabTurn = TabTurn { go: Distance::Share(1000), come: Distance::Share(1000), fades: false, covers: false };

/// How long a surface takes to rise or to come down.
const RISE: u32 = 120;

impl Material {
    fn spring(&self, damping: T, stiffness: T) -> Move {
        Move::spring(self.number(damping), self.number(stiffness))
    }

    /// Small things that change place or shape.
    pub(crate) fn fast_spatial(&self) -> Move {
        self.spring(T::FastSpatialDamping, T::FastSpatialStiffness)
    }

    /// What covers a part of the window.
    pub(crate) fn default_spatial(&self) -> Move {
        self.spring(T::DefaultSpatialDamping, T::DefaultSpatialStiffness)
    }

    pub(crate) fn fast_effects(&self) -> Move {
        self.spring(T::FastEffectsDamping, T::FastEffectsStiffness)
    }

    pub(crate) fn default_effects(&self) -> Move {
        self.spring(T::DefaultEffectsDamping, T::DefaultEffectsStiffness)
    }

    fn time_of(&self, t: T) -> u32 {
        self.number(t) as u32
    }

    /// What unfolds: 200 ms, as in our own components.
    fn unfold(&self) -> Move {
        Move::bezier(self.time_of(T::Short4), EASE_OUT)
    }

    pub(crate) fn motion(&self, c: Change) -> Option<Move> {
        // nothing goes little by little from enabled to disabled
        if c.state.has(State::DISABLED) {
            return None;
        }
        // a spring of effects, slower when it comes than when it goes
        let effects = if c.on { self.default_effects() } else { self.fast_effects() };
        Some(match c.animation {
            Animation::State => match c.part {
                Part::FieldFrame | Part::Common(Common::Field { .. } | Common::Select { .. } | Common::Combo { .. }) => self.fast_effects(),
                _ => Move::bezier(self.time_of(T::LayerTime), EASE),
            },
            Animation::Shape => return self.reshapes(c),
            Animation::Toggle => match c.part {
                // the handle; its colours go with its place
                Part::Common(Common::Switch { .. }) if c.state == State::NONE => self.fast_spatial(),
                Part::Common(Common::Switch { .. }) => return None,
                _ => effects,
            },
            Animation::Selection => match c.part {
                // the side in front is faster than the one behind: the line stretches on its way
                Part::Common(Common::Mark(Mark::Tab)) if c.on => self.fast_spatial(),
                Part::Common(Common::Mark(_)) => self.default_spatial(),
                Part::Common(Common::SliderThumb | Common::SliderTrack { .. }) => self.fast_spatial(),
                Part::Common(Common::Tab(_)) => effects,
                Part::Common(Common::Ribbon { .. }) => Move::bezier(self.time_of(T::Medium2), EASE),
                _ => self.default_effects(),
            },
            Animation::Open if c.on => self.default_spatial(),
            Animation::Open => self.fast_effects(),
            Animation::Expand => match c.part {
                Part::MenuItem => self.fast_effects(),
                Part::Common(Common::SideBar) => self.default_spatial(),
                Part::Common(Common::Chip | Common::FormedChip(_)) if c.on => self.fast_spatial(),
                Part::Common(Common::Chip | Common::FormedChip(_)) => self.default_effects(),
                _ => self.unfold(),
            },
            Animation::Label => self.fast_spatial(),
            Animation::Progress => match c.part {
                Part::Common(Common::ProgressWave { .. } | Common::ProgressRingWave { .. }) => Material::wave_move(c.on),
                Part::Common(Common::ProgressRing { .. }) => Move::bezier(self.time_of(T::Long2), [0, 0, 200, 1000]),
                _ => Move::bezier(self.time_of(T::Medium1), EVEN),
            },
            // a place that is scrolled to never goes past it
            Animation::Scroll => match c.part {
                Part::Scroll { part: ScrollPart::Thumb, .. } if c.state != State::NONE => effects,
                _ => self.default_effects(),
            },
            // the ripple has its own times, and a caret blinks
            _ => return None,
        })
    }

    /// The bits of the state that change more than colours.
    fn reshapes(&self, c: Change) -> Option<Move> {
        if let Some(how) = self.item_shape(c) {
            return Some(how);
        }
        // the focus ring grows, and is gone at once
        let ring = || c.on.then(|| Move::bezier(self.time_of(T::Short3), STANDARD));
        let chosen = c.state == State::SELECTED || c.state == State::CHECKED;
        match (c.part, c.state) {
            (Part::FieldFrame | Part::Common(Common::Field { .. } | Common::Select { .. } | Common::Combo { .. }), State::FOCUSED | State::OPEN) => Some(self.fast_spatial()),
            (Part::CheckBox, State::CHECKED | State::MIXED) => Some(self.default_spatial()),
            (Part::RadioButton, State::CHECKED) => Some(self.fast_spatial()),
            (Part::Common(Common::Switch { .. }), State::PUSHED) => Some(self.fast_spatial()),
            (Part::Common(Common::SliderThumb), State::PUSHED | State::FOCUSED) => Some(self.fast_spatial()),
            (Part::Common(Common::JoinedButton { joint: Joint::Group, .. }), State::PUSHED) => Some(self.fast_spatial()),
            (Part::Common(Common::JoinedButton { joint: Joint::Split, .. }), State::PUSHED | State::HOT | State::OPEN) => Some(self.fast_spatial()),
            (Part::Common(Common::FormedChip(form)), State::PUSHED) if form.toggle => Some(self.fast_spatial()),
            // the corners of any other stay as they are
            (Part::Common(Common::FormedButton(_, form) | Common::FormedIconButton(_, form)), State::PUSHED) if form.toggle => Some(self.fast_spatial()),
            (Part::PushButton | Part::Common(Common::Button(_) | Common::FormedButton(..) | Common::JoinedButton { .. } | Common::Chip | Common::FormedChip(_)), _) if chosen => Some(self.fast_spatial()),
            // it would bounce too much for its size
            (Part::Common(Common::IconButton(_) | Common::FormedIconButton(..)), _) if chosen => Some(self.default_effects()),
            (Part::Common(Common::RailItem | Common::NavigationItem), State::SELECTED) => Some(self.fast_spatial()),
            (Part::Common(Common::Fab | Common::FormedFab(..) | Common::FabMenuClose(_) | Common::FabMenuItem(_) | Common::Card(CardKind::Elevated) | Common::Button(_) | Common::FormedButton(..) | Common::JoinedButton { .. } | Common::Chip | Common::FormedChip(_)), State::HOT) => {
                Some(Move::bezier(RISE, if c.on { LEGACY } else { EVEN }))
            }
            (_, State::FOCUSED) => ring(),
            _ => None,
        }
    }

    pub(crate) fn layer_passage(&self, part: Part, on: bool) -> Passage {
        let time = |t| self.time_of(t);
        match part {
            // published with a container that also grows, down from 35 % of its height; here it does not: the engine cuts what is in one that grows
            // with straight sides, also at the round corners, and the text of a dialog goes up to them
            Part::Common(Common::Dialog { .. }) => {
                let slide = if on { Move::path(time(T::Long2), EMPHASIZED) } else { Move::bezier(time(T::Short3), ACCELERATE) };
                // the scrim is published as 500 when it comes: shorter, because it paints the whole window again at each frame
                let scrim = if on { T::Medium2 } else { T::Short3 };
                Passage { fade: Some(Move::linear(time(T::Short3))), slide: Some((slide, Distance::Px(50))), grow: None, scrim: Some(Move::linear(time(scrim))) }
            }
            Part::Common(Common::SideBar) => {
                let how = if on { self.default_spatial() } else { self.fast_effects() };
                let scrim = if on { self.default_effects() } else { how };
                Passage { slide: Some((how, Distance::Share(1000))), scrim: Some(scrim), ..Passage::NONE }
            }
            // menus, lists, snackbars, tooltips: published as a scale from 80 %, which is a container that grows here
            _ => {
                // what goes does not bounce: the spring would still be on its way long after the fade
                let how = if on { self.fast_spatial() } else { self.fast_effects() };
                Passage { fade: Some(self.fast_effects()), grow: Some(Grow { how, from: 800, container: true, carries: false, beside: 800 }), ..Passage::NONE }
            }
        }
    }
}

/// How much of the focus ring there is.
pub(crate) fn ring_width(whole: i32, share: i32) -> i32 {
    // it is seen from the first frame on
    if share >= ONE { whole } else { (((i64::from(whole) * i64::from(share.max(0))) >> 16) as i32 + 1).min(whole) }
}
