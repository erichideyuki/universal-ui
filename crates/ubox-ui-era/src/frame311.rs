// SPDX-License-Identifier: MPL-2.0

//! Measures and chrome of the Windows 3.11 window frame.
//!
//! The frame is a separate choice from the control visual. [`paint_311`] draws
//! the border, the title bar, the system-menu box, the minimize and maximize
//! buttons and the menu band; it leaves the title and the menu labels to the
//! caller, because text and fonts belong to the text engine, not to the theme.
//! The returned [`Frame311Text`] carries the rectangles and colours for that
//! text.
//!
//! The measures are the 3.11 metrics of the bridge spec (w311, T-07):
//! `CYCAPTION` 20, `CXSIZE` 18, `CYMENU` 18 and `CXFRAME` 4; the thin border is
//! the reference's one-pixel `f == 1` branch. The drawing is ours, from the
//! reference `frame.rs`.

use crate::canvas::{Canvas, Rect};
use crate::palette::{ColorIndex, Palette};

/// `CYCAPTION`: the title-bar metric of the 3.11 specification.
pub const CAPTION_HEIGHT: i32 = 20;

/// `CXSIZE`: the width of a caption button and of the system-menu box.
pub const CAPTION_BUTTON_WIDTH: i32 = 18;

/// `CYMENU`: the height of the menu band.
pub const MENU_BAR_HEIGHT: i32 = 18;

/// `CXFRAME`: 4, the measured `SM_CXFRAME` of the 3.11 test installation
/// (`BorderWidth` 3 + 1, w311 T-07). `CXDLGFRAME` also measures 4.
pub const FRAME_WIDTH: i32 = 4;

/// The width of the reference's one-pixel border (`SM_CXBORDER` 1, w311
/// T-07, and the `f == 1` branch).
pub const THIN_FRAME_WIDTH: i32 = 1;

/// The border/caption shape of a 3.11 window.
///
/// The values are the combinations `frame.rs` distinguishes from the window
/// style: a thick frame with corner notches, a fixed frame without them, a
/// dialog frame whose ring uses the caption colours, a one-pixel border and no
/// border at all (a maximized top-level window or a borderless window).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Frame311Border {
    /// `WS_THICKFRAME`: four-pixel ring in the active/inactive border colour,
    /// black outlines and corner notches.
    Thick,
    /// A four-pixel frame without `WS_THICKFRAME` and without the dialog flag:
    /// the ring uses the active/inactive border colour and there are no
    /// notches.
    Fixed,
    /// A four-pixel dialog frame without `WS_THICKFRAME`: the ring uses the
    /// active/inactive caption colour and there are no notches.
    Dialog,
    /// `WS_BORDER`: a one-pixel black outline, no ring and no notches.
    Thin,
    /// No border: the reference's `f == 0` case.
    NoBorder,
}

/// Which parts a 3.11 frame has.
///
/// The default is the usual resizable top-level window with a caption and a
/// menu bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame311Style {
    /// The border/caption shape; see [`Frame311Border`].
    pub border: Frame311Border,
    /// Draw the title bar. Without it the system-menu box and the minimize and
    /// maximize buttons do not exist either.
    pub caption: bool,
    /// Draw the system-menu box at the left of the title bar.
    pub system_menu: bool,
    /// Draw the minimize button.
    pub minimize: bool,
    /// Draw the maximize button.
    pub maximize: bool,
    /// Draw the menu band below the title bar.
    pub menu_bar: bool,
}

impl Default for Frame311Style {
    fn default() -> Self {
        Self {
            border: Frame311Border::Thick,
            caption: true,
            system_menu: true,
            minimize: true,
            maximize: true,
            menu_bar: true,
        }
    }
}

/// The window state that affects the frame layout and the caption glyphs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Frame311WindowState {
    /// The normal restored window.
    #[default]
    Normal,
    /// A minimized window: the normal border remains and the minimize button
    /// shows the restore glyph, as the reference does.
    Minimized,
    /// A maximized window: the frame is borderless and the maximize button
    /// shows the restore glyph.
    Maximized,
}

/// The rectangles of a 3.11 frame, in window coordinates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame311Layout {
    /// Width of the window the layout was made for.
    pub width: i32,
    /// Height of the window the layout was made for.
    pub height: i32,
    /// Width of the effective border on each side (zero when maximized or
    /// borderless).
    pub frame: i32,
    /// The effective border shape (no border when maximized or borderless).
    pub border: Frame311Border,
    /// The window state that determines the border and the caption glyphs.
    pub window: Frame311WindowState,
    /// The title bar, when the style has one.
    pub caption: Option<Rect>,
    /// The system-menu box, when the style has a caption and one.
    pub system_menu: Option<Rect>,
    /// The minimize button, when the style has a caption and one.
    pub minimize: Option<Rect>,
    /// The maximize button, when the style has a caption and one.
    pub maximize: Option<Rect>,
    /// The menu band, when the style has one.
    pub menu_bar: Option<Rect>,
    /// Where the caller draws the title, when there is a caption. The reference
    /// centers the title in this rectangle.
    pub caption_text: Option<Rect>,
    /// The client area below the frame, the caption and the menu band.
    pub client: Rect,
}

impl Frame311Layout {
    /// Lays out a 3.11 frame of `width` by `height` in the given window state.
    ///
    /// A maximized frame is borderless and puts the caption at the top edge,
    /// as the reference does; a minimized one keeps the normal border. The
    /// window must be large enough for the frame; the caller is expected to
    /// keep at least the frame width plus the caption height.
    #[must_use]
    pub fn new(width: i32, height: i32, style: Frame311Style, window: Frame311WindowState) -> Self {
        let (frame, border) = if window == Frame311WindowState::Maximized {
            (0, Frame311Border::NoBorder)
        } else {
            let frame = match style.border {
                Frame311Border::Thick | Frame311Border::Fixed | Frame311Border::Dialog => {
                    FRAME_WIDTH
                }
                Frame311Border::Thin => THIN_FRAME_WIDTH,
                Frame311Border::NoBorder => 0,
            };
            (frame, style.border)
        };
        let caption = style
            .caption
            .then(|| [frame, frame, width - frame, frame + CAPTION_HEIGHT - 2]);
        let mut top = frame;
        if caption.is_some() {
            top += CAPTION_HEIGHT - 1;
        }
        let system_menu = caption.and_then(|c| {
            style
                .system_menu
                .then(|| [frame, c[1], frame + CAPTION_BUTTON_WIDTH, c[3]])
        });
        let mut right = width - frame;
        let maximize = caption.and_then(|c| {
            style.maximize.then(|| {
                let rect = [right - CAPTION_BUTTON_WIDTH, c[1], right, c[3]];
                right -= CAPTION_BUTTON_WIDTH;
                rect
            })
        });
        let minimize = caption.and_then(|c| {
            style
                .minimize
                .then(|| [right - CAPTION_BUTTON_WIDTH, c[1], right, c[3]])
        });
        let menu_bar = style.menu_bar.then(|| {
            let rect = [frame, top, width - frame, top + MENU_BAR_HEIGHT];
            top += MENU_BAR_HEIGHT + 1;
            rect
        });
        let client = [frame, top, width - frame, height - frame];
        let caption_text = caption.map(|c| {
            let left = system_menu.map_or(c[0], |rect| rect[2] + 1);
            let text_right = minimize.or(maximize).map_or(c[2], |rect| rect[0] - 1);
            [left + 2, c[1], text_right - 2, c[3]]
        });
        Self {
            width,
            height,
            frame,
            border,
            window,
            caption,
            system_menu,
            minimize,
            maximize,
            menu_bar,
            caption_text,
            client,
        }
    }
}

/// A caption button that can be held down.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Frame311Button {
    /// The minimize button.
    Minimize,
    /// The maximize button.
    Maximize,
}

/// What the frame painting needs to know about the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame311State {
    /// The window is active. The inactive frame uses the inactive caption and
    /// border colours.
    pub active: bool,
    /// The caption button held down, with the pressed bevel and the shifted
    /// glyph of the reference.
    pub pressed: Option<Frame311Button>,
    /// The system-menu box is selected (the system menu is open), so the
    /// reference inverts it.
    pub system_menu_selected: bool,
    /// The caller's rectangle for the selected menu item. The theme fills it
    /// with the highlight colour, as the reference does; the caller owns the
    /// menu tracking, the item widths and the label (drawn in the highlight
    /// text colour).
    pub menu_selected: Option<Rect>,
}

/// Where the caller draws the text the theme does not draw.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame311Text {
    /// The rectangle for the title, when the frame has a caption. The
    /// reference centers the title in it.
    pub caption: Option<Rect>,
    /// The title colour, in COLORREF.
    pub caption_color: u32,
    /// The menu band, when the frame has one. The caller computes the item
    /// widths from its own font, as the reference does.
    pub menu_bar: Option<Rect>,
    /// The colour for the menu labels, in COLORREF.
    pub menu_text_color: u32,
}

/// Paints the 3.11 frame chrome on `canvas`.
///
/// `palette` supplies every system colour, so a caller can draw the 3.11 frame
/// with the selected control palette (the current reference behaviour) or with
/// [`Palette::W311`]. The canvas and the layout must describe the same window.
///
/// The title and the menu labels are not drawn; use the returned
/// [`Frame311Text`]. The selected menu item is only a caller-provided
/// rectangle that this function fills with the highlight colour; the menu
/// tracking, the item widths, the labels and the frame hit-testing are outside
/// this drawing module.
pub fn paint_311(
    palette: &Palette,
    canvas: &mut Canvas<'_>,
    layout: &Frame311Layout,
    state: Frame311State,
) -> Frame311Text {
    debug_assert_eq!(
        canvas.width(),
        layout.width,
        "canvas and frame layout widths differ"
    );
    debug_assert_eq!(
        canvas.height(),
        layout.height,
        "canvas and frame layout heights differ"
    );
    let (width, height) = (layout.width, layout.height);
    let frame = layout.frame;
    let black = palette.get(ColorIndex::WindowFrame);

    match layout.border {
        Frame311Border::Thick | Frame311Border::Fixed | Frame311Border::Dialog => {
            let ring = if layout.border == Frame311Border::Dialog {
                palette.get(if state.active {
                    ColorIndex::ActiveCaption
                } else {
                    ColorIndex::InactiveCaption
                })
            } else {
                palette.get(if state.active {
                    ColorIndex::ActiveBorder
                } else {
                    ColorIndex::InactiveBorder
                })
            };
            for edge in [
                [0, 0, width, frame],
                [0, height - frame, width, height],
                [0, 0, frame, height],
                [width - frame, 0, width, height],
            ] {
                canvas.fill(edge, ring);
            }
            for inset in [0, frame - 1] {
                canvas.outline([inset, inset, width - inset, height - inset], black);
            }
            if layout.border == Frame311Border::Thick {
                // The notches where a diagonal drag begins.
                let notch = CAPTION_BUTTON_WIDTH + frame;
                for x in [notch, width - notch - 1] {
                    canvas.line_v(x, 0, frame, black);
                    canvas.line_v(x, height - frame, height, black);
                }
                for y in [notch, height - notch - 1] {
                    canvas.line_h(0, frame, y, black);
                    canvas.line_h(width - frame, width, y, black);
                }
            }
        }
        Frame311Border::Thin => {
            canvas.outline([0, 0, width, height], black);
        }
        Frame311Border::NoBorder => {}
    }

    if let Some(caption) = layout.caption {
        canvas.fill(
            caption,
            palette.get(if state.active {
                ColorIndex::ActiveCaption
            } else {
                ColorIndex::InactiveCaption
            }),
        );
        canvas.line_h(frame, width - frame, caption[3], black);

        if let Some(system_menu) = layout.system_menu {
            canvas.fill(system_menu, palette.get(ColorIndex::ButtonFace));
            canvas.line_v(system_menu[2], system_menu[1], system_menu[3], black);
            // The system-menu box: a light bar with a black outline and a shadow.
            let (cx, cy) = (
                (system_menu[0] + system_menu[2]) / 2,
                (system_menu[1] + system_menu[3]) / 2,
            );
            canvas.fill(
                [cx - 6, cy - 1, cx + 7, cy + 3],
                palette.get(ColorIndex::ButtonShadow),
            );
            canvas.fill([cx - 7, cy - 2, cx + 6, cy + 2], black);
            canvas.fill(
                [cx - 6, cy - 1, cx + 5, cy + 1],
                palette.get(ColorIndex::ButtonHighlight),
            );
            if state.system_menu_selected {
                canvas.invert(system_menu);
            }
        }

        if let Some(maximize) = layout.maximize {
            canvas.line_v(maximize[0] - 1, caption[1], caption[3], black);
            let glyph = if layout.window == Frame311WindowState::Maximized {
                CaptionGlyph::Restore
            } else {
                CaptionGlyph::Maximize
            };
            caption_button(
                palette,
                canvas,
                maximize,
                glyph,
                state.pressed == Some(Frame311Button::Maximize),
            );
        }
        if let Some(minimize) = layout.minimize {
            canvas.line_v(minimize[0] - 1, caption[1], caption[3], black);
            let glyph = if layout.window == Frame311WindowState::Minimized {
                CaptionGlyph::Restore
            } else {
                CaptionGlyph::Minimize
            };
            caption_button(
                palette,
                canvas,
                minimize,
                glyph,
                state.pressed == Some(Frame311Button::Minimize),
            );
        }
    }

    if let Some(menu_bar) = layout.menu_bar {
        canvas.fill(menu_bar, palette.get(ColorIndex::Menu));
        canvas.line_h(frame, width - frame, menu_bar[3], black);
        if let Some(selected) = state.menu_selected {
            canvas.fill(selected, palette.get(ColorIndex::Highlight));
        }
    }

    Frame311Text {
        caption: layout.caption_text,
        caption_color: palette.get(if state.active {
            ColorIndex::CaptionText
        } else {
            ColorIndex::InactiveCaptionText
        }),
        menu_bar: layout.menu_bar,
        menu_text_color: palette.get(ColorIndex::MenuText),
    }
}

/// The three caption glyphs of the reference.
#[derive(Clone, Copy)]
enum CaptionGlyph {
    Minimize,
    Maximize,
    Restore,
}

/// A caption button in relief, with its triangle or restore glyph.
fn caption_button(
    palette: &Palette,
    canvas: &mut Canvas<'_>,
    rect: Rect,
    glyph: CaptionGlyph,
    pressed: bool,
) {
    let face = palette.get(ColorIndex::ButtonFace);
    let shadow = palette.get(ColorIndex::ButtonShadow);
    let light = palette.get(ColorIndex::ButtonHighlight);
    let ink = palette.get(ColorIndex::WindowFrame);
    let [x0, y0, x1, y1] = rect;
    canvas.fill(rect, face);
    if pressed {
        canvas.line_h(x0, x1, y0, shadow);
        canvas.line_v(x0, y0, y1, shadow);
    } else {
        canvas.line_h(x0, x1 - 1, y0, light);
        canvas.line_v(x0, y0, y1 - 1, light);
        canvas.line_h(x0 + 1, x1 - 2, y0 + 1, light);
        canvas.line_v(x0 + 1, y0 + 1, y1 - 2, light);
        canvas.line_h(x0, x1, y1 - 1, shadow);
        canvas.line_v(x1 - 1, y0, y1, shadow);
        canvas.line_h(x0 + 1, x1, y1 - 2, shadow);
        canvas.line_v(x1 - 2, y0 + 1, y1, shadow);
    }
    let offset = i32::from(pressed);
    let (cx, cy) = ((x0 + x1) / 2 + offset, (y0 + y1) / 2 + offset);
    let triangle = |canvas: &mut Canvas<'_>, base_y: i32, up: bool, size: i32| {
        for i in 0..size {
            let y = base_y - size / 2 + i;
            let half = if up { i } else { size - 1 - i };
            canvas.fill([cx - half, y, cx + half + 1, y + 1], ink);
        }
    };
    match glyph {
        CaptionGlyph::Minimize => triangle(canvas, cy + 1, false, 4),
        CaptionGlyph::Maximize => triangle(canvas, cy, true, 4),
        CaptionGlyph::Restore => {
            triangle(canvas, cy - 3, true, 3);
            triangle(canvas, cy + 3, false, 3);
        }
    }
}
