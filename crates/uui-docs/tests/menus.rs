// SPDX-License-Identifier: MPL-2.0

//! The two menus of Material.

use uui_core::*;
use uui_overlays::{MenuEntry, MenuPopup};
use uui_testkit::{Plain, shot_ui, ui};
use uui_theme_material::{Material, Seed};

fn entries() -> Vec<MenuEntry> {
    vec![
        MenuEntry::new(1, "New").shortcut("Ctrl+N"),
        MenuEntry::separator(),
        MenuEntry::new(3, "Wrap lines").checked(true),
        MenuEntry::new(5, "Recent").submenu(vec![MenuEntry::new(51, "a.txt"), MenuEntry::new(52, "b.txt")]),
    ]
}

fn rows(ui: &mut Ui, id: NodeId) -> Vec<Rect> {
    ui.access().into_iter().filter(|n| n.id == id && n.item.is_some()).map(|n| n.rect).collect()
}

/// The baseline menu of Material: its published measures, and the highlight from edge to edge; its submenu is as itself. The same menu in a theme with one look.
#[test]
fn a_baseline_menu_has_its_own_look() {
    for baseline in [false, true] {
        let mut ui = ui(Box::new(Material::new(Seed::Blue, false)), Box::new(Plain::default()), (600, 500), Flex::column());
        let popup = MenuPopup::new(entries()).baseline(baseline).active_first();
        let id = ui.open_layer(Box::new(popup), MenuPopup::layer_at(40, 30), None);
        ui.layout();
        let image = shot_ui(&mut ui, (600, 500));
        let r = ui.rect(id);
        let rows = rows(&mut ui, id);
        let (item, side, pad) = if baseline { (48, 0, 8) } else { (44, 2, 2) };
        assert_eq!((rows[0][3] - rows[0][1], rows[0][0] - r[0], rows[0][1] - r[1]), (item, side, pad));
        // the highlight at the edge, at half its height
        let y = (rows[0][1] + rows[0][3]) / 2;
        assert_eq!(image.at(r[0], y) == image.at(r[0] + 8, y), baseline);
        ui.key(Key::End, Mods::default());
        ui.key(Key::Right, Mods::default());
        ui.layout();
        let sub = ui.focus().unwrap();
        let sub = self::rows(&mut ui, sub);
        assert_eq!(sub[0][3] - sub[0][1], item);
    }
    let size = |baseline| {
        let mut ui = ui(Box::new(Plain::default()), Box::new(Plain::default()), (600, 500), Flex::column());
        let id = ui.open_layer(Box::new(MenuPopup::new(entries()).baseline(baseline)), MenuPopup::layer_at(40, 30), None);
        ui.layout();
        (ui.rect(id), shot_ui(&mut ui, (600, 500)).pixels)
    };
    assert!(size(false) == size(true));
}
