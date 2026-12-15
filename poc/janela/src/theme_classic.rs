// SPDX-License-Identifier: MPL-2.0
//! The classic era look of the menu and the drop-down (destination: `uui-theme-era`), from the host's system
//! colours: the 9x branches of `visual::Theme` (`bevel9x`, `field_frame`, `drop_button`), a raised frame for the popup, the
//! highlight colour on the marked item, the grey text colour for the disabled ones. It is what Windows 9x gets, and
//! what the host theme falls back to when the host cannot paint its own menus.
//!
//! Only the 9x branches are used; the 10/11 branches of `visual.rs` are not touched. The colours are indexes of the
//! public `GetSysColor` (Microsoft Learn, "GetSysColor function", recorded in `fontes-publicas.md`): COLOR_MENU 4,
//! COLOR_MENUTEXT 7, COLOR_WINDOW 5, COLOR_WINDOWTEXT 8, COLOR_HIGHLIGHT 13, COLOR_HIGHLIGHTTEXT 14, COLOR_BTNFACE 15,
//! COLOR_BTNSHADOW 16, COLOR_GRAYTEXT 17, COLOR_BTNTEXT 18, COLOR_BTNHIGHLIGHT 20. The relief itself (light on the top
//! left, dark below) is the existing `bevel9x`, whose origin is prior knowledge declared in the README.
//!
//! **Conhecimento previo** (prior knowledge, declared like `bevel9x`; no test or public contract backs it): the etched
//! separator (a shadow line over a highlight line), the shape of the check mark, the highlight colour on the marked
//! item, and the numbers of `metric` (item height, paddings, columns, widths), which are otherwise our choice this round.
use crate::canvas::{Canvas, Rect};
use crate::theme::{Drawn, Label, Metric, Part, PartPainter, Role, State};
use crate::visual::{COLOR_BTNFACE, COLOR_BTNHIGHLIGHT, COLOR_BTNSHADOW, COLOR_BTNTEXT, COLOR_GRAYTEXT, COLOR_HIGHLIGHT, COLOR_HIGHLIGHTTEXT, COLOR_WINDOW, COLOR_WINDOWTEXT, Theme, Visual};

/// COLOR_MENU and COLOR_MENUTEXT (`GetSysColor` page; not among the constants of `visual.rs`).
const COLOR_MENU: usize = 4;
const COLOR_MENUTEXT: usize = 7;

pub struct ClassicTheme {
    era: Theme,
    /// The height of the small text: the caption row (our choice this round).
    small: i32,
    /// The height of an item row (our choice this round: the label font plus the room around it).
    item: i32,
}

impl ClassicTheme {
    /// `colors`: the host's system colours (`Host::system_colors`); `small` the height of the small font and `item` of
    /// the label font, from which the rows are measured.
    pub fn new(colors: [u32; 21], small: i32, item: i32) -> ClassicTheme {
        // `Theme { .. }` and not `Theme::new(Visual::W9x, ..)`: `new` takes the palette of the visual, and here the host's own
        // system colours must be used with the 9x drawing
        ClassicTheme { era: Theme { visual: Visual::W9x, colors }, small, item }
    }

    fn c(&self, i: usize) -> u32 {
        self.era.c(i)
    }

    fn lit(st: State) -> bool {
        st.has(State::SELECTED) || st.has(State::HOT) || st.has(State::PUSHED)
    }
}

impl PartPainter for ClassicTheme {
    fn draw(&self, cv: &mut Canvas, part: Part, r: Rect, st: State, _under: Option<u32>) -> Drawn {
        let (x, y, w, h) = (r[0], r[1], r[2] - r[0], r[3] - r[1]);
        match part {
            Part::MenuPopup => {
                cv.fill(r, self.c(COLOR_MENU));
                self.era.bevel9x(cv, r, false);
            }
            Part::MenuItem => {
                if Self::lit(st) {
                    cv.fill(r, self.c(COLOR_HIGHLIGHT));
                }
            }
            Part::MenuSeparator => {
                // prior knowledge: the etched line
                let my = y + h / 2 - 1;
                cv.fill([x, my, x + w, my + 1], self.c(COLOR_BTNSHADOW));
                cv.fill([x, my + 1, x + w, my + 2], self.c(COLOR_BTNHIGHLIGHT));
            }
            Part::MenuCheck => {
                // prior knowledge (the shape): a 7 x 7 check mark, centred vertically in the column, a little in from its left edge
                let color = self.label(Part::MenuItem, st).color;
                let (cx, cy) = (x + 4, y + (h - 7) / 2);
                for (dx, dy) in [(0, 3), (1, 4), (2, 5), (3, 4), (4, 3), (5, 2), (6, 1)] {
                    cv.fill([cx + dx, cy + dy - 1, cx + dx + 1, cy + dy + 2], color);
                }
            }
            Part::FieldFrame => {
                cv.fill(r, if st.has(State::DISABLED) { self.c(COLOR_BTNFACE) } else { self.c(COLOR_WINDOW) });
                self.era.field_frame(cv, r, st.has(State::FOCUSED));
            }
            Part::DropButton => {
                // the button sits inside the frame: 2 px from the edges
                self.era.drop_button(cv, [x, y + 2, x + w, y + h - 2], st.has(State::PUSHED));
            }
        }
        Drawn::Done
    }

    fn label(&self, part: Part, st: State) -> Label {
        let color = match part {
            Part::DropButton => self.c(COLOR_BTNTEXT),
            Part::FieldFrame => {
                if st.has(State::DISABLED) { self.c(COLOR_GRAYTEXT) } else { self.c(COLOR_WINDOWTEXT) }
            }
            _ => {
                if st.has(State::DISABLED) {
                    self.c(COLOR_GRAYTEXT)
                } else if Self::lit(st) {
                    self.c(COLOR_HIGHLIGHTTEXT)
                } else {
                    self.c(COLOR_MENUTEXT)
                }
            }
        };
        Label { color, emboss: None }
    }

    fn text_color(&self, role: Role, st: State) -> u32 {
        match role {
            Role::Secondary => self.label(Part::MenuItem, st).color,
            Role::Caption => self.c(COLOR_GRAYTEXT),
            Role::Surface => self.c(COLOR_MENU),
        }
    }

    /// Prior knowledge / our choice this round: no number here comes from a contract or a test.
    fn metric(&self, metric: Metric, _extent: i32) -> Option<i32> {
        Some(match metric {
            Metric::MenuItemHeight => self.item + 4,
            Metric::MenuItemInset => 3,
            Metric::MenuTextInset => 6,
            Metric::MenuPadding => 3,
            Metric::MenuSeparatorHeight => 8,
            Metric::MenuCaptionHeight => self.small + 8,
            Metric::MenuCheckColumn => 18,
            Metric::MenuSecondaryGap => 12,
            Metric::MenuMinWidth => 80,
            Metric::MenuMaxWidth => return None,
            Metric::PopupOverhang => 0,
            Metric::FieldTextInset => 4,
            Metric::FieldTrail => 20,
            Metric::FieldArrowWidth => 16,
            Metric::FieldArrowInset => 2,
        })
    }

    fn name(&self) -> &'static str {
        "classico"
    }
}
