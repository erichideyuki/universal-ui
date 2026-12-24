// SPDX-License-Identifier: MPL-2.0

//! The loading indicator in a theme without one, and what it tells.

use uui_controls::{LoadingIndicator, Progress};
use uui_core::{Flex, Role, Size, Widget};
use uui_testkit::{Plain, shot_ui, ui};

const SIZE: (i32, i32) = (120, 80);

fn painted(w: impl Widget) -> (uui_testkit::Shot, (i32, i32)) {
    let mut ui = ui(Box::<Plain>::default(), Box::<Plain>::default(), SIZE, Flex::row().pad(8));
    let root = ui.root();
    let id = ui.add(root, w);
    let image = shot_ui(&mut ui, SIZE);
    let r = ui.rect(id);
    (image, (r[2] - r[0], r[3] - r[1]))
}

#[test]
fn a_theme_without_one_shows_its_ring() {
    for size in [None, Some(30)] {
        let (mut ring, mut loading) = (Progress::ring("Loading").busy(), LoadingIndicator::new("Loading").contained());
        if let Some(size) = size {
            (ring, loading) = (ring.length(size), loading.size(size));
        }
        let (a, b) = (painted(ring), painted(loading));
        assert!(a.0.pixels == b.0.pixels && a.1 == b.1, "{size:?}: {:?} {:?}", a.1, b.1);
    }
    let (a, b) = (painted(Progress::ring("Pull").value(400)), painted(LoadingIndicator::new("Pull").value(400)));
    assert!(a.0.pixels == b.0.pixels);
    assert_eq!(Size::Loading.parent(), Some(Size::ProgressRing));
}

#[test]
fn it_tells_that_it_is_busy_or_how_far_it_is() {
    let mut loading = LoadingIndicator::new("Loading");
    assert_eq!((loading.access().role, loading.access().value, loading.animates()), (Role::Progress, None, true));
    loading.set_value(Some(400));
    assert_eq!((loading.access().value.as_deref(), loading.animates(), loading.done()), (Some("40%"), false, Some(400)));
}
