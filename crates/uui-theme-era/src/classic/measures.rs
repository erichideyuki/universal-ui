// SPDX-License-Identifier: MPL-2.0

//! The measures of the classic looks, each with where it comes from.
//!
//! The tags are those of `ORIGEM-classic.md`, which also lists every
//! [`OURS`]: a measure with no source, chosen by us.

use uui_theme::Size;

/// Bridge w311, T-07 and T-20: measured on 3.11.
const B_W311: &str = "B-w311";
/// The layout guide of *Windows User Experience* (1999), base 6 x 13.
const L99: &str = "L-99";
/// The layout guide of Windows 7.
const L7: &str = "L-7";
/// Version 5 controls measured on the host, for 9x.
const H5: &str = "H5";
/// Version 6 controls, system metrics and `uxtheme` parts measured on the
/// host, for 10/11.
const H6: &str = "H6";
/// The Windows Classic theme of WPF.
const WPF: &str = "WPF";
/// Measured on two captures of Word 97, on NT 3.51 and on 95 (`docs/ribbon.md` §3).
const C97: &str = "C-w97";
/// No source: our choice.
pub(super) const OURS: &str = "ours";

/// Logical pixels and the source tag.
pub(super) type Own = (i32, &'static str);

/// No value of its own: that of `Size::parent`, or 0.
const NONE: Own = (-1, "");

/// The measure in 3.11, 9x and 10/11.
#[rustfmt::skip]
pub(super) const fn measures(size: Size) -> [Own; 3] {
    match size {
        //                          3.11          9x           10/11
        Size::Button =>            [(24, OURS),    (23, L99),   (23, L7)],
        Size::ButtonPad =>         [(12, OURS),    (12, OURS),  (10, OURS)],
        Size::ButtonMin =>         [(75, OURS),    (75, L99),   (75, L7)],
        Size::IconButton =>        [(24, OURS),    (22, H5),    (22, H6)],
        Size::IconButtonWidth =>   [NONE,          (23, H5),    (23, H6)],
        Size::Icon =>              [(16, OURS),    (16, L99),   (16, H6)],
        Size::Fab =>               [(40, OURS),    (40, OURS),  (32, OURS)],
        Size::Field =>             [(22, OURS),    (23, L99),   (23, L7)],
        Size::Select =>            [NONE,          (21, H5),    (23, L7)],
        Size::FieldPad =>          [(4, OURS),     (3, H5),     (6, H6)],
        Size::Check =>             [(13, OURS),    (13, H5),    (13, H6)],
        // 13 and not the 12 of H5: a circle of 12 cannot have the centre of
        // the check box above it
        Size::Radio =>             [NONE,          (13, WPF),   (13, H6)],
        Size::CheckRow =>          [(16, OURS),    (16, L99),   (17, L7)],
        Size::ButtonGap =>         [(4, OURS),     (4, OURS),   (5, OURS)],
        Size::LabelGap =>          [(5, OURS),     (5, L99),    (5, H6)],
        Size::SwitchWidth =>       [(28, OURS),    (28, OURS),  (32, OURS)],
        Size::SwitchHeight =>      [(14, OURS),    (14, OURS),  (16, OURS)],
        Size::SliderThumb =>       [(11, OURS),    (11, H5),    (11, H6)],
        Size::SliderThumbHeight => [(21, OURS),    (21, WPF),   (22, H6)],
        // H5: the thumb and 2 more. It measured 22 + 2, and this thumb is 21
        Size::SliderTrack =>       [(23, OURS),    (23, H5),    (24, L7)],
        Size::Progress =>          [(16, OURS),    (16, OURS),  (15, L7)],
        Size::Tab =>               [(21, OURS),    (20, H5),    (22, H6)],
        Size::TabPad =>            [(8, OURS),     (6, H5),     (6, H6)],
        Size::Segment =>           [(24, OURS),    (23, OURS),  (23, OURS)],
        Size::Chip =>              [(22, OURS),    (21, OURS),  (23, OURS)],
        Size::Row =>               [(18, OURS),    (17, H5),    (19, H6)],
        Size::TreeRow =>           [NONE,          (16, H5),    (18, H6)],
        Size::ColumnHeader =>      [(18, OURS),    (17, H5),    (24, H6)],
        Size::MenuItem =>          [(18, OURS),    (17, WPF),   (22, H6)],
        Size::MenuSeparator =>     [(9, OURS),     (9, WPF),    (9, H6)],
        Size::MenuPad =>           [(3, OURS),     (4, WPF),    (2, H6)],
        Size::MenuLead =>          [(20, OURS),    (20, OURS),  (28, H6)],
        // 18 and the line below
        Size::MenuBar =>           [(19, B_W311),  (19, OURS),  (20, H6)],
        Size::ToolBar =>           [(30, OURS),    (23, L99),   (28, H6)],
        Size::StatusBar =>         [(20, OURS),    (20, H5),    (23, H6)],
        Size::SideItem =>          [(20, OURS),    (20, OURS),  (22, OURS)],
        Size::SideIndent =>        [NONE,          (19, H5),    (19, H6)],
        Size::RailItem =>          [(54, OURS),    (54, OURS),  (48, OURS)],
        Size::Rail =>              [(72, OURS),    (72, OURS),  (64, OURS)],
        Size::SideBar =>           [(180, OURS),   (180, OURS), (200, OURS)],
        Size::NavigationBar =>     [(44, OURS),    (44, OURS),  (48, OURS)],
        Size::ScrollBar =>         [(17, B_W311),  (16, OURS),  (17, H6)],
        Size::CardPad =>           [(8, OURS),     (14, L99),   (9, L7)],
        Size::DialogPad =>         [(11, OURS),    (11, L99),   (11, L7)],
        Size::Gap =>               [(6, OURS),     (6, L99),    (7, L7)],
        Size::Spacing =>           [(8, OURS),     (11, L99),   (11, L7)],
        Size::CalendarDay =>       [(22, OURS),    (15, H5),    (15, H6)],
        Size::CalendarDayWidth =>  [NONE,          (23, H5),    (31, H6)],
        Size::Tool =>              [(22, C97),     (22, C97),   (22, OURS)],
        Size::ToolWidth =>         [(23, C97),     (23, C97),   (22, OURS)],
        Size::ToolIcon =>          [(16, C97),     (16, C97),   (16, OURS)],
        Size::ToolIconLarge =>     [(28, OURS),    (28, OURS),  (28, OURS)],
        Size::RibbonTitle =>       [(17, OURS),    (17, OURS),  (17, OURS)],
        Size::LooseTitle =>        [(18, C97),     (15, C97),   (18, OURS)],
        _ =>                       [NONE; 3],
    }
}
