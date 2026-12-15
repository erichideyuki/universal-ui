// SPDX-License-Identifier: MPL-2.0

//! The era visuals, their palettes and the drawing of the six control families.

use crate::canvas::{Canvas, Rect};
use crate::palette::{ColorIndex, Palette};

/// The control visual chosen by the app.
///
/// `Native` is not a theme of this module: it means the host paints and lends
/// its system colours. [`EraVisual::palette`] returns `None` for it, and
/// [`EraVisual::uses_host`] marks the choice. When no host painter is available,
/// the drawing routines of this module fall back to the 10/11 drawing with the
/// host palette, which is the behaviour already covered by the reference
/// (`Visual::painter` in `user/visual.rs`).
///
/// `Xp` and `W7` have no drawing of their own yet: they use the nearest one
/// (9x and 10/11) and inherit its palette, as the reference documents.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum EraVisual {
    /// The host theme: the host painter and the host system colours.
    #[default]
    Native,
    /// Windows 3.11.
    W311,
    /// Windows 95, 98 and ME.
    W9x,
    /// Windows XP. Drawing pending: uses the 9x painter and palette.
    Xp,
    /// Windows 7. Drawing pending: uses the 10/11 painter and palette.
    W7,
    /// Windows 10 and 11.
    W10,
}

/// The painter that actually draws a control.
///
/// It is the resolution of [`EraVisual::painter`]: XP resolves to 9x, 7 and
/// native resolve to 10/11.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Painter {
    /// The 3.11 drawing.
    W311,
    /// The two-layer bevel of 95/98/ME.
    W9x,
    /// The flat 10/11 drawing, also the fallback for native and 7.
    W10,
}

impl EraVisual {
    /// Whether the consumer should ask the host to paint with its own theme.
    ///
    /// Only [`EraVisual::Native`] is true. The host colours enter through
    /// [`Theme::new`]; the host painter itself is outside this crate.
    #[must_use]
    pub const fn uses_host(self) -> bool {
        matches!(self, Self::Native)
    }

    /// The painter used for the controls.
    ///
    /// For [`EraVisual::Native`] this is the documented fallback (10/11); the
    /// consumer must try the host painter first.
    #[must_use]
    pub const fn painter(self) -> Painter {
        match self {
            Self::Native | Self::W7 | Self::W10 => Painter::W10,
            Self::Xp | Self::W9x => Painter::W9x,
            Self::W311 => Painter::W311,
        }
    }

    /// The built-in system palette, or `None` for the host visual.
    ///
    /// XP inherits the 9x palette and 7 inherits the 10/11 palette while their
    /// own drawings are pending.
    #[must_use]
    pub const fn palette(self) -> Option<Palette> {
        match self {
            Self::Native => None,
            _ => Some(match self.painter() {
                Painter::W311 => Palette::W311,
                Painter::W9x => Palette::W9X,
                Painter::W10 => Palette::W10,
            }),
        }
    }
}

/// The state of a push button as far as the drawing is concerned.
///
/// The label, its font and the dotted focus rectangle around it are the common
/// component's; [`Theme::push`] paints only the button.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PushState {
    /// The button is held down.
    pub pushed: bool,
    /// The button is the default action of the dialog.
    pub is_default: bool,
    /// The button has the keyboard focus.
    pub focused: bool,
}

/// The state of a check box.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CheckState {
    /// Not checked.
    #[default]
    Unchecked,
    /// Checked.
    Checked,
    /// The third, indeterminate state.
    Indeterminate,
}

/// A control visual with the system colours it draws with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Theme {
    visual: EraVisual,
    colors: Palette,
}

impl Theme {
    /// Binds a visual to its palette.
    ///
    /// A version visual always uses its own built-in palette and ignores
    /// `host`. [`EraVisual::Native`] uses `host`; read it from the platform
    /// (`GetSysColor` and the theme message) and pass it here.
    #[must_use]
    pub const fn new(visual: EraVisual, host: Palette) -> Self {
        let colors = match visual.palette() {
            Some(palette) => palette,
            None => host,
        };
        Self { visual, colors }
    }

    /// The chosen visual.
    #[must_use]
    pub const fn visual(&self) -> EraVisual {
        self.visual
    }

    /// The painter that actually draws the controls.
    #[must_use]
    pub const fn painter(&self) -> Painter {
        self.visual.painter()
    }

    /// The whole system palette in use.
    #[must_use]
    pub const fn colors(&self) -> Palette {
        self.colors
    }

    /// One system colour, in COLORREF.
    #[must_use]
    pub const fn color(&self, index: ColorIndex) -> u32 {
        self.colors.get(index)
    }

    /// The default background of dialogs and controls: the window colour on
    /// 3.11, the button face from 9x on.
    #[must_use]
    pub fn face(&self) -> u32 {
        if self.painter() == Painter::W311 {
            self.color(ColorIndex::Window)
        } else {
            self.color(ColorIndex::ButtonFace)
        }
    }

    /// Whether the common component should draw the dotted focus rectangle
    /// around the label. The 10/11 drawing marks focus on the border instead.
    #[must_use]
    pub const fn focus_dots(&self) -> bool {
        !matches!(self.painter(), Painter::W10)
    }

    /// How many pixels the field frame occupies on each side: two on 9x, one
    /// on the other painters.
    #[must_use]
    pub const fn field_inset(&self) -> i32 {
        if matches!(self.painter(), Painter::W9x) {
            2
        } else {
            1
        }
    }

    /// The 9x two-layer bevel: light on the top and left, dark on the bottom
    /// and right, or the reverse when sunken.
    fn bevel9x(&self, canvas: &mut Canvas<'_>, rect: Rect, sunken: bool) {
        let highlight = self.color(ColorIndex::ButtonHighlight);
        let shadow = self.color(ColorIndex::ButtonShadow);
        let black = 0x000000;
        let face = self.color(ColorIndex::ButtonFace);
        let (a, b, c, d) = if sunken {
            (shadow, highlight, black, face)
        } else {
            (highlight, black, face, shadow)
        };
        let [x0, y0, x1, y1] = rect;
        canvas.fill([x0, y0, x1, y0 + 1], a);
        canvas.fill([x0, y0, x0 + 1, y1], a);
        canvas.fill([x0, y1 - 1, x1, y1], b);
        canvas.fill([x1 - 1, y0, x1, y1], b);
        let inner = [x0 + 1, y0 + 1, x1 - 1, y1 - 1];
        canvas.fill([inner[0], inner[1], inner[2], inner[1] + 1], c);
        canvas.fill([inner[0], inner[1], inner[0] + 1, inner[3]], c);
        canvas.fill([inner[0], inner[3] - 1, inner[2], inner[3]], d);
        canvas.fill([inner[2] - 1, inner[1], inner[2], inner[3]], d);
    }

    /// Paints a push button at `rect`.
    ///
    /// `background` is the COLORREF behind the control; the 3.11 drawing shows
    /// it through the rounded corners. Returns the vertical offset of the
    /// label: one pixel down while a 3.11 or 9x button is held, zero otherwise
    /// (the flat 10/11 drawing never moves the label).
    pub fn push(
        &self,
        canvas: &mut Canvas<'_>,
        rect: Rect,
        state: PushState,
        background: u32,
    ) -> i32 {
        let [x0, y0, x1, y1] = rect;
        match self.painter() {
            Painter::W311 => {
                canvas.fill(rect, background);
                let frame = self.color(ColorIndex::WindowFrame);
                let border = if state.is_default { 2 } else { 1 };
                canvas.fill([x0 + 1, y0, x1 - 1, y0 + border], frame);
                canvas.fill([x0 + 1, y1 - border, x1 - 1, y1], frame);
                canvas.fill([x0, y0 + 1, x0 + border, y1 - 1], frame);
                canvas.fill([x1 - border, y0 + 1, x1, y1 - 1], frame);
                let inner = [x0 + border, y0 + border, x1 - border, y1 - border];
                let face = self.color(ColorIndex::ButtonFace);
                let shadow = self.color(ColorIndex::ButtonShadow);
                let light = self.color(ColorIndex::ButtonHighlight);
                canvas.fill(inner, face);
                if state.pushed {
                    canvas.fill([inner[0], inner[1], inner[2], inner[1] + 1], shadow);
                    canvas.fill([inner[0], inner[1], inner[0] + 1, inner[3]], shadow);
                } else {
                    canvas.fill([inner[0], inner[1], inner[2] - 1, inner[1] + 1], light);
                    canvas.fill([inner[0], inner[1], inner[0] + 1, inner[3] - 1], light);
                    canvas.fill([inner[0], inner[3] - 2, inner[2], inner[3]], shadow);
                    canvas.fill([inner[2] - 2, inner[1], inner[2], inner[3]], shadow);
                    canvas.fill(
                        [inner[0] + 1, inner[1] + 1, inner[2] - 2, inner[1] + 2],
                        light,
                    );
                    canvas.fill(
                        [inner[0] + 1, inner[1] + 1, inner[0] + 2, inner[3] - 2],
                        light,
                    );
                }
                i32::from(state.pushed)
            }
            Painter::W9x => {
                let face = self.color(ColorIndex::ButtonFace);
                canvas.fill(rect, face);
                let mut inner = rect;
                if state.is_default || state.focused {
                    canvas.outline(rect, 0x000000);
                    inner = [x0 + 1, y0 + 1, x1 - 1, y1 - 1];
                }
                if state.pushed {
                    canvas.outline(inner, self.color(ColorIndex::ButtonShadow));
                } else {
                    self.bevel9x(canvas, inner, false);
                }
                i32::from(state.pushed)
            }
            Painter::W10 => {
                // Flat 10/11 button: the face fills the whole rectangle and a
                // one-pixel edge closes it. The edge takes the highlight
                // colour when the button is focused or is the dialog default,
                // the shadow colour otherwise. While held, the face takes the
                // shadow tone; the label does not move.
                let face = self.color(ColorIndex::ButtonFace);
                let shadow = self.color(ColorIndex::ButtonShadow);
                let edge = if state.focused || state.is_default {
                    self.color(ColorIndex::Highlight)
                } else {
                    shadow
                };
                canvas.fill(rect, face);
                canvas.outline(rect, edge);
                if state.pushed {
                    canvas.fill([x0 + 1, y0 + 1, x1 - 1, y1 - 1], shadow);
                    canvas.outline(rect, edge);
                }
                0
            }
        }
    }

    /// Paints the box of a check box; `rect` must be square.
    ///
    /// The label and its spacing are the common component's. `pushed` paints
    /// the inner area with the face colour, as the reference does.
    pub fn checkbox(&self, canvas: &mut Canvas<'_>, rect: Rect, state: CheckState, pushed: bool) {
        let [x0, y0, x1, y1] = rect;
        let size = x1 - x0;
        let window = self.color(ColorIndex::Window);
        let face = self.color(ColorIndex::ButtonFace);
        let text = self.color(ColorIndex::WindowText);
        let gray = self.color(ColorIndex::GrayText);
        let inner = if pushed || state == CheckState::Indeterminate {
            face
        } else {
            window
        };
        match self.painter() {
            Painter::W311 => {
                canvas.fill(rect, self.color(ColorIndex::WindowFrame));
                canvas.fill([x0 + 1, y0 + 1, x1 - 1, y1 - 1], inner);
                if state != CheckState::Unchecked {
                    let ink = if state == CheckState::Indeterminate {
                        gray
                    } else {
                        text
                    };
                    for i in 2..size - 2 {
                        canvas.fill([x0 + i, y0 + i, x0 + i + 1, y0 + i + 1], ink);
                        canvas.fill([x1 - 1 - i, y0 + i, x1 - i, y0 + i + 1], ink);
                    }
                }
            }
            Painter::W9x => {
                canvas.fill(rect, inner);
                self.bevel9x(canvas, rect, true);
                if state != CheckState::Unchecked {
                    let ink = if state == CheckState::Indeterminate {
                        gray
                    } else {
                        text
                    };
                    self.check_mark(canvas, rect, ink);
                }
            }
            Painter::W10 => {
                // Flat 10/11 box: one-pixel shadow edge, the shared interior
                // (window, or face while held or indeterminate), a tick in the
                // text colour when checked and a centred dash in the grey
                // colour when indeterminate.
                canvas.fill(rect, inner);
                canvas.outline(rect, self.color(ColorIndex::ButtonShadow));
                match state {
                    CheckState::Unchecked => {}
                    CheckState::Checked => self.check_mark(canvas, rect, text),
                    CheckState::Indeterminate => {
                        let y = y0 + size / 2;
                        canvas.fill([x0 + 3, y, x1 - 3, y + 1], gray);
                    }
                }
            }
        }
    }

    fn check_mark(&self, canvas: &mut Canvas<'_>, rect: Rect, ink: u32) {
        let size = rect[2] - rect[0];
        let (x0, y0) = (rect[0], rect[1]);
        // A tick that goes down to about 40% of the box and back up to the corner.
        let middle = size * 2 / 5;
        for i in 0..size - 4 {
            let x = x0 + 2 + i;
            let y = if i <= middle - 2 {
                y0 + size / 2 - 1 + i
            } else {
                y0 + size / 2 - 1 + (middle - 2) - (i - (middle - 2))
            };
            canvas.fill([x, y, x + 1, y + 2], ink);
        }
    }

    /// Paints the 12 by 12 ring of a radio button, centred in `rect`.
    ///
    /// The label is the common component's. `pushed` changes the inner colour,
    /// as the reference does.
    pub fn radio(&self, canvas: &mut Canvas<'_>, rect: Rect, checked: bool, pushed: bool) {
        // A 12 by 12 circle, painted pixel by pixel; the ring opens on the
        // diagonals.
        const RING: [&str; 12] = [
            "....XXXX....",
            "..XX....XX..",
            ".X........X.",
            ".X........X.",
            "X..........X",
            "X..........X",
            "X..........X",
            "X..........X",
            ".X........X.",
            ".X........X.",
            "..XX....XX..",
            "....XXXX....",
        ];
        const DOT: [&str; 4] = [".XX.", "XXXX", "XXXX", ".XX."];
        let window = self.color(ColorIndex::Window);
        let face = self.color(ColorIndex::ButtonFace);
        let text = self.color(ColorIndex::WindowText);
        let frame = self.color(ColorIndex::WindowFrame);
        let shadow = self.color(ColorIndex::ButtonShadow);
        let light = self.color(ColorIndex::ButtonHighlight);
        let painter = self.painter();
        let (x0, y0) = (
            rect[0] + (rect[2] - rect[0] - 12) / 2,
            rect[1] + (rect[3] - rect[1] - 12) / 2,
        );
        // The well is the window colour; while the button is held the face
        // colour takes its place.
        let inner = if pushed { face } else { window };
        let ring_color = |x: usize, y: usize| -> u32 {
            match painter {
                Painter::W311 => frame,
                // 9x: sunken, dark on the top and left, light on the bottom
                // and right.
                Painter::W9x => {
                    if x + y < 11 {
                        shadow
                    } else {
                        light
                    }
                }
                // 10/11: a flat ring, in the highlight colour when checked and
                // in the shadow colour when not.
                Painter::W10 => {
                    if checked {
                        self.color(ColorIndex::Highlight)
                    } else {
                        shadow
                    }
                }
            }
        };
        for (y, row) in RING.iter().enumerate() {
            let cells = row.as_bytes();
            let first = cells.iter().position(|&c| c == b'X').unwrap_or(0);
            let last = cells.iter().rposition(|&c| c == b'X').unwrap_or(0);
            for (x, &cell) in cells.iter().enumerate() {
                if x < first || x > last {
                    continue;
                }
                let color = if cell == b'X' {
                    ring_color(x, y)
                } else {
                    inner
                };
                let (px, py) = (x0 + x as i32, y0 + y as i32);
                canvas.fill([px, py, px + 1, py + 1], color);
            }
        }
        if checked {
            // The flat 10/11 dot follows the ring; the older painters use the
            // window text colour.
            let dot = if painter == Painter::W10 {
                self.color(ColorIndex::Highlight)
            } else {
                text
            };
            for (y, row) in DOT.iter().enumerate() {
                for (x, &cell) in row.as_bytes().iter().enumerate() {
                    if cell == b'X' {
                        let (px, py) = (x0 + 4 + x as i32, y0 + 4 + y as i32);
                        canvas.fill([px, py, px + 1, py + 1], dot);
                    }
                }
            }
        }
    }

    /// Paints the frame of a group box. The caller fills the interior and puts
    /// the caption on top of the upper line.
    pub fn group(&self, canvas: &mut Canvas<'_>, rect: Rect) {
        match self.painter() {
            Painter::W311 => canvas.outline(rect, self.color(ColorIndex::WindowFrame)),
            Painter::W9x => {
                let (x0, y0, x1, y1) = (rect[0], rect[1], rect[2], rect[3]);
                let shadow = self.color(ColorIndex::ButtonShadow);
                let light = self.color(ColorIndex::ButtonHighlight);
                canvas.outline([x0 + 1, y0 + 1, x1, y1], light);
                canvas.outline([x0, y0, x1 - 1, y1 - 1], shadow);
            }
            // Flat 10/11 group frame: a single shadow line.
            Painter::W10 => canvas.outline(rect, self.color(ColorIndex::ButtonShadow)),
        }
    }

    /// Paints the frame of a field: a list, a closed combo box or an edit field
    /// with a border. The interior is the caller's.
    pub fn field_frame(&self, canvas: &mut Canvas<'_>, rect: Rect, focused: bool) {
        match self.painter() {
            Painter::W311 => canvas.outline(rect, self.color(ColorIndex::WindowFrame)),
            Painter::W9x => self.bevel9x(canvas, rect, true),
            // Flat 10/11 field: a one-pixel edge, in the highlight colour while
            // the field has the focus and in the shadow colour otherwise.
            Painter::W10 => {
                let edge = if focused {
                    self.color(ColorIndex::Highlight)
                } else {
                    self.color(ColorIndex::ButtonShadow)
                };
                canvas.outline(rect, edge);
            }
        }
    }

    /// Paints the arrow button of a combo box at `rect`.
    pub fn drop_button(&self, canvas: &mut Canvas<'_>, rect: Rect, pressed: bool) {
        let face = self.color(ColorIndex::ButtonFace);
        let text = self.color(ColorIndex::ButtonText);
        let inner = match self.painter() {
            Painter::W311 => {
                canvas.fill(rect, self.color(ColorIndex::WindowFrame));
                let inner = [rect[0] + 1, rect[1] + 1, rect[2] - 1, rect[3] - 1];
                canvas.fill(inner, face);
                if !pressed {
                    let shadow = self.color(ColorIndex::ButtonShadow);
                    let light = self.color(ColorIndex::ButtonHighlight);
                    canvas.fill([inner[0], inner[1], inner[2], inner[1] + 1], light);
                    canvas.fill([inner[0], inner[1], inner[0] + 1, inner[3]], light);
                    canvas.fill([inner[0], inner[3] - 1, inner[2], inner[3]], shadow);
                    canvas.fill([inner[2] - 1, inner[1], inner[2], inner[3]], shadow);
                }
                inner
            }
            Painter::W9x => {
                canvas.fill(rect, face);
                if pressed {
                    canvas.outline(rect, self.color(ColorIndex::ButtonShadow));
                } else {
                    self.bevel9x(canvas, rect, false);
                }
                rect
            }
            // Flat 10/11 arrow button: the face, or the shadow tone while
            // pressed, closed by a one-pixel shadow edge.
            Painter::W10 => {
                let shadow = self.color(ColorIndex::ButtonShadow);
                canvas.fill(rect, if pressed { shadow } else { face });
                canvas.outline(rect, shadow);
                rect
            }
        };
        let (cx, cy) = ((inner[0] + inner[2]) / 2, (inner[1] + inner[3]) / 2);
        for d in 0..4 {
            canvas.fill([cx - 3 + d, cy - 1 + d, cx + 4 - d, cy + d], text);
        }
    }
}
