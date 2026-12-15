// SPDX-License-Identifier: MPL-2.0

//! Text artefacts: palettes, selection resolution, frame geometry and drawing
//! results that are not pixels of a reference image.

use ubox_ui_era::{
    CAPTION_BUTTON_WIDTH, CAPTION_HEIGHT, Canvas, ColorIndex, EraVisual, FRAME_WIDTH,
    Frame311Border, Frame311Layout, Frame311State, Frame311Style, Frame311WindowState,
    MENU_BAR_HEIGHT, Painter, Palette, THIN_FRAME_WIDTH, Theme, paint_311,
};

const PALETTE_311: [u32; 21] = [
    0xC0C0C0, 0xC0C0C0, 0x800000, 0xFFFFFF, 0xFFFFFF, 0xFFFFFF, 0x000000, 0x000000, 0x000000,
    0xFFFFFF, 0xC0C0C0, 0xC0C0C0, 0xFFFFFF, 0x800000, 0xFFFFFF, 0xC0C0C0, 0x808080, 0x808080,
    0x000000, 0x000000, 0xFFFFFF,
];

// Prior knowledge (universal-box/docs/projeto/fontes-publicas.md line 23), not a bridge
// measurement; replace with a host GetSysColor test (10/11) and a bridge request (9x).
const PALETTE_9X: [u32; 21] = [
    0xC0C0C0, 0x808000, 0x800000, 0x808080, 0xC0C0C0, 0xFFFFFF, 0x000000, 0x000000, 0x000000,
    0xFFFFFF, 0xC0C0C0, 0xC0C0C0, 0x808080, 0x800000, 0xFFFFFF, 0xC0C0C0, 0x808080, 0x808080,
    0x000000, 0xC0C0C0, 0xFFFFFF,
];

const PALETTE_10: [u32; 21] = [
    0xC8C8C8, 0x000000, 0xD1B499, 0xDBCDBF, 0xF0F0F0, 0xFFFFFF, 0x646464, 0x000000, 0x000000,
    0x000000, 0xB4B4B4, 0xFCF7F4, 0xABABAB, 0xD77800, 0xFFFFFF, 0xF0F0F0, 0xA0A0A0, 0x6D6D6D,
    0x000000, 0x000000, 0xFFFFFF,
];

#[test]
fn palettes_match_the_reference() {
    assert_eq!(Palette::W311.colors(), &PALETTE_311);
    assert_eq!(Palette::W9X.colors(), &PALETTE_9X);
    assert_eq!(Palette::W10.colors(), &PALETTE_10);
}

#[test]
fn color_indices_are_the_public_system_colors() {
    let indices = [
        (ColorIndex::Scrollbar, 0),
        (ColorIndex::Background, 1),
        (ColorIndex::ActiveCaption, 2),
        (ColorIndex::InactiveCaption, 3),
        (ColorIndex::Menu, 4),
        (ColorIndex::Window, 5),
        (ColorIndex::WindowFrame, 6),
        (ColorIndex::MenuText, 7),
        (ColorIndex::WindowText, 8),
        (ColorIndex::CaptionText, 9),
        (ColorIndex::ActiveBorder, 10),
        (ColorIndex::InactiveBorder, 11),
        (ColorIndex::AppWorkspace, 12),
        (ColorIndex::Highlight, 13),
        (ColorIndex::HighlightText, 14),
        (ColorIndex::ButtonFace, 15),
        (ColorIndex::ButtonShadow, 16),
        (ColorIndex::GrayText, 17),
        (ColorIndex::ButtonText, 18),
        (ColorIndex::InactiveCaptionText, 19),
        (ColorIndex::ButtonHighlight, 20),
    ];
    for (index, expected) in indices {
        assert_eq!(index as usize, expected, "{index:?}");
    }
}

#[test]
fn selection_resolves_to_the_reference_painters() {
    let cases = [
        (EraVisual::Native, Painter::W10, None, true),
        (EraVisual::W311, Painter::W311, Some(Palette::W311), false),
        (EraVisual::W9x, Painter::W9x, Some(Palette::W9X), false),
        (EraVisual::Xp, Painter::W9x, Some(Palette::W9X), false),
        (EraVisual::W7, Painter::W10, Some(Palette::W10), false),
        (EraVisual::W10, Painter::W10, Some(Palette::W10), false),
    ];
    for (visual, painter, palette, uses_host) in cases {
        assert_eq!(visual.painter(), painter, "painter of {visual:?}");
        assert_eq!(visual.palette(), palette, "palette of {visual:?}");
        assert_eq!(visual.uses_host(), uses_host, "host flag of {visual:?}");
    }
}

#[test]
fn only_the_host_visual_borrows_the_host_palette() {
    let host = Palette::W9X;
    let native = Theme::new(EraVisual::Native, host);
    assert_eq!(native.visual(), EraVisual::Native);
    assert_eq!(native.colors(), Palette::W9X);
    assert_eq!(
        Theme::new(EraVisual::W311, Palette::W10).colors(),
        Palette::W311
    );
    assert_eq!(
        Theme::new(EraVisual::W9x, Palette::W10).colors(),
        Palette::W9X
    );
    assert_eq!(
        Theme::new(EraVisual::Xp, Palette::W10).colors(),
        Palette::W9X
    );
    assert_eq!(Theme::new(EraVisual::W7, host).colors(), Palette::W10);
    assert_eq!(Theme::new(EraVisual::W10, host).colors(), Palette::W10);
}

#[test]
fn face_focus_and_field_inset_follow_the_painter() {
    let host = Palette::W9X;
    let w311 = Theme::new(EraVisual::W311, host);
    let w9x = Theme::new(EraVisual::W9x, host);
    let xp = Theme::new(EraVisual::Xp, host);
    let w7 = Theme::new(EraVisual::W7, host);
    let w10 = Theme::new(EraVisual::W10, host);
    let native = Theme::new(EraVisual::Native, host);

    assert_eq!(w311.face(), 0xFFFFFF);
    assert_eq!(w9x.face(), 0xC0C0C0);
    assert_eq!(xp.face(), 0xC0C0C0);
    assert_eq!(w7.face(), 0xF0F0F0);
    assert_eq!(w10.face(), 0xF0F0F0);
    assert_eq!(native.face(), 0xC0C0C0);

    assert!(w311.focus_dots());
    assert!(w9x.focus_dots());
    assert!(xp.focus_dots());
    assert!(!w7.focus_dots());
    assert!(!w10.focus_dots());
    assert!(!native.focus_dots());

    assert_eq!(w311.field_inset(), 1);
    assert_eq!(w9x.field_inset(), 2);
    assert_eq!(xp.field_inset(), 2);
    assert_eq!(w7.field_inset(), 1);
    assert_eq!(w10.field_inset(), 1);
    assert_eq!(native.field_inset(), 1);
}

#[test]
fn frame_metrics_are_the_311_specification() {
    assert_eq!(CAPTION_HEIGHT, 20);
    assert_eq!(CAPTION_BUTTON_WIDTH, 18);
    assert_eq!(MENU_BAR_HEIGHT, 18);
    // SM_CXFRAME = 4 = BorderWidth 3 + 1 (w311 T-07).
    assert_eq!(FRAME_WIDTH, 4);
    // SM_CXBORDER = 1 (w311 T-07).
    assert_eq!(THIN_FRAME_WIDTH, 1);
}

#[test]
fn frame_layout_has_the_reference_rectangles() {
    let layout = Frame311Layout::new(
        200,
        140,
        Frame311Style::default(),
        Frame311WindowState::Normal,
    );
    assert_eq!(layout.width, 200);
    assert_eq!(layout.height, 140);
    assert_eq!(layout.frame, 4);
    assert_eq!(layout.border, Frame311Border::Thick);
    assert_eq!(layout.window, Frame311WindowState::Normal);
    assert_eq!(layout.caption, Some([4, 4, 196, 22]));
    assert_eq!(layout.system_menu, Some([4, 4, 22, 22]));
    assert_eq!(layout.maximize, Some([178, 4, 196, 22]));
    assert_eq!(layout.minimize, Some([160, 4, 178, 22]));
    assert_eq!(layout.menu_bar, Some([4, 23, 196, 41]));
    assert_eq!(layout.caption_text, Some([25, 4, 157, 22]));
    assert_eq!(layout.client, [4, 42, 196, 136]);
}

#[test]
fn frame_layout_without_the_optional_parts() {
    let style = Frame311Style {
        system_menu: false,
        minimize: false,
        maximize: false,
        menu_bar: false,
        ..Frame311Style::default()
    };
    let layout = Frame311Layout::new(200, 140, style, Frame311WindowState::Normal);
    assert_eq!(layout.caption, Some([4, 4, 196, 22]));
    assert_eq!(layout.system_menu, None);
    assert_eq!(layout.minimize, None);
    assert_eq!(layout.maximize, None);
    assert_eq!(layout.menu_bar, None);
    assert_eq!(layout.caption_text, Some([6, 4, 194, 22]));
    assert_eq!(layout.client, [4, 23, 196, 136]);
}

#[test]
fn frame_layout_maximized_is_borderless_and_keeps_the_caption() {
    let layout = Frame311Layout::new(
        200,
        140,
        Frame311Style::default(),
        Frame311WindowState::Maximized,
    );
    assert_eq!(layout.frame, 0);
    assert_eq!(layout.border, Frame311Border::NoBorder);
    assert_eq!(layout.window, Frame311WindowState::Maximized);
    assert_eq!(layout.caption, Some([0, 0, 200, 18]));
    assert_eq!(layout.system_menu, Some([0, 0, 18, 18]));
    assert_eq!(layout.maximize, Some([182, 0, 200, 18]));
    assert_eq!(layout.minimize, Some([164, 0, 182, 18]));
    assert_eq!(layout.menu_bar, Some([0, 19, 200, 37]));
    assert_eq!(layout.caption_text, Some([21, 0, 161, 18]));
    assert_eq!(layout.client, [0, 38, 200, 140]);
}

#[test]
fn frame_layout_minimized_keeps_the_normal_border() {
    let layout = Frame311Layout::new(
        200,
        140,
        Frame311Style::default(),
        Frame311WindowState::Minimized,
    );
    assert_eq!(layout.frame, 4);
    assert_eq!(layout.border, Frame311Border::Thick);
    assert_eq!(layout.window, Frame311WindowState::Minimized);
    assert_eq!(layout.caption, Some([4, 4, 196, 22]));
    assert_eq!(layout.client, [4, 42, 196, 136]);
}

#[test]
fn frame_layout_thin_border() {
    let style = Frame311Style {
        border: Frame311Border::Thin,
        ..Frame311Style::default()
    };
    let layout = Frame311Layout::new(200, 140, style, Frame311WindowState::Normal);
    assert_eq!(layout.frame, 1);
    assert_eq!(layout.border, Frame311Border::Thin);
    assert_eq!(layout.caption, Some([1, 1, 199, 19]));
    assert_eq!(layout.system_menu, Some([1, 1, 19, 19]));
    assert_eq!(layout.maximize, Some([181, 1, 199, 19]));
    assert_eq!(layout.minimize, Some([163, 1, 181, 19]));
    assert_eq!(layout.menu_bar, Some([1, 20, 199, 38]));
    assert_eq!(layout.caption_text, Some([22, 1, 160, 19]));
    assert_eq!(layout.client, [1, 39, 199, 139]);
}

#[test]
fn frame_layout_without_a_caption() {
    let style = Frame311Style {
        border: Frame311Border::Fixed,
        caption: false,
        ..Frame311Style::default()
    };
    let layout = Frame311Layout::new(200, 140, style, Frame311WindowState::Normal);
    assert_eq!(layout.frame, 4);
    assert_eq!(layout.border, Frame311Border::Fixed);
    assert_eq!(layout.caption, None);
    assert_eq!(layout.system_menu, None);
    assert_eq!(layout.minimize, None);
    assert_eq!(layout.maximize, None);
    assert_eq!(layout.menu_bar, Some([4, 4, 196, 22]));
    assert_eq!(layout.caption_text, None);
    assert_eq!(layout.client, [4, 23, 196, 136]);
}

#[test]
fn frame_layout_border_variants_use_the_reference_measures() {
    let fixed = Frame311Layout::new(
        200,
        140,
        Frame311Style {
            border: Frame311Border::Fixed,
            ..Frame311Style::default()
        },
        Frame311WindowState::Normal,
    );
    assert_eq!(fixed.frame, 4);
    assert_eq!(fixed.border, Frame311Border::Fixed);

    let dialog = Frame311Layout::new(
        200,
        140,
        Frame311Style {
            border: Frame311Border::Dialog,
            ..Frame311Style::default()
        },
        Frame311WindowState::Normal,
    );
    assert_eq!(dialog.frame, 4);
    assert_eq!(dialog.border, Frame311Border::Dialog);

    let none = Frame311Layout::new(
        200,
        140,
        Frame311Style {
            border: Frame311Border::NoBorder,
            ..Frame311Style::default()
        },
        Frame311WindowState::Normal,
    );
    assert_eq!(none.frame, 0);
    assert_eq!(none.border, Frame311Border::NoBorder);
}

#[test]
fn frame_painting_returns_the_title_and_menu_text_contract() {
    let layout = Frame311Layout::new(
        200,
        140,
        Frame311Style::default(),
        Frame311WindowState::Normal,
    );
    let mut pixels = vec![0_u32; 200 * 140];
    let mut canvas = Canvas::new(&mut pixels, 200, 140);
    canvas.fill([0, 0, 200, 140], Palette::W311.get(ColorIndex::Window));

    let active = paint_311(
        &Palette::W311,
        &mut canvas,
        &layout,
        Frame311State {
            active: true,
            pressed: None,
            system_menu_selected: false,
            menu_selected: None,
        },
    );
    assert_eq!(active.caption, Some([25, 4, 157, 22]));
    assert_eq!(active.caption_color, 0xFFFFFF);
    assert_eq!(active.menu_bar, Some([4, 23, 196, 41]));
    assert_eq!(active.menu_text_color, 0x000000);

    let inactive = paint_311(
        &Palette::W311,
        &mut canvas,
        &layout,
        Frame311State {
            active: false,
            pressed: None,
            system_menu_selected: false,
            menu_selected: None,
        },
    );
    assert_eq!(inactive.caption, active.caption);
    assert_eq!(inactive.caption_color, 0x000000);
    assert_eq!(inactive.menu_bar, active.menu_bar);
}

#[test]
fn frame_without_a_caption_returns_no_caption_text() {
    let style = Frame311Style {
        border: Frame311Border::Fixed,
        caption: false,
        ..Frame311Style::default()
    };
    let layout = Frame311Layout::new(200, 140, style, Frame311WindowState::Normal);
    let mut pixels = vec![0_u32; 200 * 140];
    let mut canvas = Canvas::new(&mut pixels, 200, 140);
    let text = paint_311(
        &Palette::W311,
        &mut canvas,
        &layout,
        Frame311State {
            active: true,
            pressed: None,
            system_menu_selected: false,
            menu_selected: None,
        },
    );
    assert_eq!(text.caption, None);
    assert_eq!(text.menu_bar, Some([4, 4, 196, 22]));
}

#[test]
fn frame_paints_the_selected_menu_item_highlight() {
    let layout = Frame311Layout::new(
        200,
        140,
        Frame311Style::default(),
        Frame311WindowState::Normal,
    );
    let mut pixels = vec![0_u32; 200 * 140];
    let mut canvas = Canvas::new(&mut pixels, 200, 140);
    canvas.fill([0, 0, 200, 140], Palette::W311.get(ColorIndex::Window));
    paint_311(
        &Palette::W311,
        &mut canvas,
        &layout,
        Frame311State {
            active: true,
            pressed: None,
            system_menu_selected: false,
            menu_selected: Some([4, 23, 60, 41]),
        },
    );
    // The selected item uses COLOR_HIGHLIGHT (0x800000 COLORREF, 0x000080 RGB).
    assert_eq!(canvas.pixels()[30 * 200 + 10], 0x000080);
    // The rest of the menu band stays COLOR_MENU (white).
    assert_eq!(canvas.pixels()[30 * 200 + 70], 0x00FFFFFF);
    // The bottom line is not covered by an item rectangle that ends at it.
    assert_eq!(canvas.pixels()[41 * 200 + 10], 0x000000);
}

#[test]
fn canvas_inverts_pixels_for_the_selected_system_menu() {
    // w311 T-16: each component becomes 255 minus it.
    let mut pixels = [0_u32; 16];
    let mut canvas = Canvas::new(&mut pixels, 4, 4);
    canvas.fill([0, 0, 4, 4], 0x00123456);
    canvas.invert([1, 1, 3, 3]);
    assert_eq!(canvas.pixels()[0], 0x00563412);
    assert_eq!(canvas.pixels()[5], 0x00A9CBED);
    assert_eq!(canvas.pixels()[10], 0x00A9CBED);
    assert_eq!(canvas.pixels()[15], 0x00563412);
}

#[test]
fn canvas_clips_partial_repaints() {
    let mut pixels = vec![0_u32; 100];
    let mut canvas = Canvas::new(&mut pixels, 10, 10);
    canvas.set_clip([2, 2, 4, 4]);
    canvas.fill([0, 0, 10, 10], 0x00FFFFFF);
    assert_eq!(canvas.pixels()[2 * 10 + 2], 0x00FFFFFF);
    assert_eq!(canvas.pixels()[3 * 10 + 3], 0x00FFFFFF);
    assert_eq!(canvas.pixels()[12], 0);
    assert_eq!(canvas.pixels()[4 * 10 + 4], 0);
}
