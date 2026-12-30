// SPDX-License-Identifier: MPL-2.0

//! A small reference picture of each command. `UUI_BLESS=1` writes them.

use uui_paint::{Cache, Painter};
use uui_testkit::{check, shot};

mod scenes;
use scenes::{SCENES, SIDE};

#[test]
fn each_command_has_its_picture() {
    let mut cache = Cache::new();
    for (name, scene) in SCENES {
        let image = shot(SIDE, SIDE, 0xFF_FFFF, |t| scene(&mut Painter::new(t, &mut cache)));
        check(env!("CARGO_MANIFEST_DIR"), name, &image);
    }
}
