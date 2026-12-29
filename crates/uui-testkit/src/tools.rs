// SPDX-License-Identifier: MPL-2.0

//! The parts of a ribbon and of the movable toolbars on a sheet, for the reference images of the themes
//! (`docs/ribbon.md` §3), and the seam of a chosen tab with its ribbon.

use uui_core::{ColorRole, Common, DockSide, Part, Place, Rect, Size, State, Style, Target};

use crate::{Shot, shot};

/// The width of the sheet, in logical pixels; its height is [`HEIGHT`].
pub const WIDTH: i32 = 460;
/// The height of the sheet.
pub const HEIGHT: i32 = 480;

const PLAIN: State = State::NONE;

/// Every part in its states, at the scale of the theme, over the colour of a window. There is no text: the sheet shows
/// what the theme paints and nothing else.
pub fn sheet(style: &dyn Style) -> Shot {
    let scale = style.tuning().scale;
    let k = |v: i32| scale.px(v);
    let ground = style.color(ColorRole::Window);
    shot(k(WIDTH), k(HEIGHT), ground, |t| paint(style, t))
}

fn paint(style: &dyn Style, t: &mut dyn Target) {
    let scale = style.tuning().scale;
    let k = |v: i32| scale.px(v);
    let size = |s: Size| scale.px(style.size(s));
    let shape = style.tools().scaled(scale);
    let colors = style.default_colors();
    let mut draw = |part: Common, r: Rect, s: State| {
        style.draw(t, Part::Common(part), r, s.with(State::ACTIVE), colors);
    };
    let (tool, wide) = (size(Size::Tool), size(Size::ToolWidth));
    let box_at = |x: i32, y: i32, w: i32, h: i32| [x, y, x + w, y + h];

    // the tabs and what the chosen one opens, then the same over the document
    let tab = size(Size::Tab);
    let foot = k(6) + tab;
    let surface = [k(8), foot - scale.stroke(1), k(196), foot + k(52)];
    draw(Common::Ribbon { over: false }, surface, PLAIN);
    for (i, s) in [PLAIN, State::SELECTED, State::HOT].into_iter().enumerate() {
        let x = k(16) + i as i32 * k(48);
        draw(Common::Tab(Place::of(i, 3)), box_at(x, k(6), k(48), tab), s);
    }
    draw(Common::Ribbon { over: true }, box_at(k(208), foot, k(180), k(52)), PLAIN);
    for i in 0..3 {
        draw(Common::Tool { place: Place::Only, column: false }, box_at(k(216) + i * (wide + shape.gap), foot + k(8), wide, tool), [PLAIN, State::HOT, State::CHECKED][i as usize]);
    }

    // a tool in each state, in a bar
    let states = [
        PLAIN,
        State::HOT,
        State::PUSHED,
        State::OPEN,
        State::CHECKED,
        State::CHECKED.with(State::HOT),
        State::SELECTED,
        State::DISABLED,
        State::CHECKED.with(State::DISABLED),
        State::FOCUSED,
    ];
    let y = k(100);
    let bar_height = tool + shape.bar_pad[1] + shape.bar_pad[3];
    let step = wide + k(10);
    draw(Common::MovableBar { whole: false }, box_at(k(8), y, k(16) + states.len() as i32 * step, bar_height), PLAIN);
    draw(Common::ToolHandle, box_at(k(8) + shape.bar_pad[0] - k(1), y + shape.bar_pad[1], shape.handle[0], tool), PLAIN);
    for (i, s) in states.into_iter().enumerate() {
        draw(Common::Tool { place: Place::Only, column: false }, box_at(k(22) + i as i32 * step, y + shape.bar_pad[1], wide, tool), s);
    }

    // split tools, side by side and one over the other, one line over each other
    let y = y + bar_height + k(10);
    let pairs = [
        (PLAIN, PLAIN),
        (State::HOT, PLAIN),
        (PLAIN, State::HOT),
        (State::PUSHED, State::PUSHED.with(State::OPEN)),
        (State::CHECKED, PLAIN),
        (PLAIN, State::FOCUSED),
    ];
    let line = scale.stroke(1);
    for (i, (first, second)) in pairs.into_iter().enumerate() {
        let x = k(8) + i as i32 * (wide + shape.arrow + k(12));
        draw(Common::Tool { place: Place::First, column: false }, box_at(x, y, wide, tool), first);
        draw(Common::Tool { place: Place::Last, column: false }, box_at(x + wide - line, y, shape.arrow + line, tool), second);
    }
    let y = y + tool + k(8);
    for (i, (first, second)) in pairs.into_iter().enumerate() {
        let x = k(8) + i as i32 * (wide + shape.arrow + k(12));
        draw(Common::Tool { place: Place::First, column: true }, box_at(x, y, wide, tool), first);
        draw(Common::Tool { place: Place::Last, column: true }, box_at(x, y + tool - line, wide, shape.arrow + line), second);
    }

    // the box of a list
    let y = y + tool + shape.arrow + k(10);
    let boxes = [PLAIN, State::HOT, State::OPEN, State::DISABLED, State::FOCUSED];
    for (i, s) in boxes.into_iter().enumerate() {
        draw(Common::ToolBox, box_at(k(10) + i as i32 * k(78), y, k(70), tool), s);
    }

    // separators, handles of a bar at a side, and the docks of the four sides
    let y = y + tool + k(10);
    let [sep, long] = shape.separator;
    draw(Common::ToolSeparator, box_at(k(8), y, sep, long.max(tool)), PLAIN);
    draw(Common::ToolSeparator, box_at(k(20), y + k(8), wide, sep), PLAIN);
    draw(Common::ToolHandle, box_at(k(60), y, shape.handle[0], tool), PLAIN);
    draw(Common::ToolHandle, box_at(k(76), y + k(8), wide, shape.handle[0]), PLAIN);
    for (i, side) in DockSide::ALL.into_iter().enumerate() {
        draw(Common::ToolDock { side }, box_at(k(128) + i as i32 * k(56), y, k(48), k(34)), PLAIN);
    }
    // a locked row
    draw(Common::MovableBar { whole: true }, box_at(k(358), y, k(36), bar_height), PLAIN);

    // a loose toolbar with its button in each state
    let y = y + k(48);
    let title = size(Size::LooseTitle);
    let [bw, bh] = shape.loose_close;
    let border = shape.loose_border;
    let loose = box_at(k(12), y, k(130), title + 2 * border + tool + shape.loose_pad[1] + shape.loose_pad[3]);
    draw(Common::LooseBar { title }, loose, PLAIN);
    let close = box_at(loose[2] - border - scale.stroke(1) - bw, loose[1] + border + (title - bh) / 2, bw, bh);
    draw(Common::LooseClose, close, PLAIN);
    for i in 0..3 {
        draw(Common::Tool { place: Place::Only, column: false }, box_at(loose[0] + border + shape.loose_pad[0] + i * (wide + shape.gap), loose[1] + border + title + shape.loose_pad[1], wide, tool), PLAIN);
    }
    for (i, s) in [PLAIN, State::HOT, State::PUSHED, State::FOCUSED].into_iter().enumerate() {
        // on a title of its own, as the cross has the colour of it
        let x = k(160) + i as i32 * k(56);
        let bar = box_at(x, y, k(44), title + 2 * border + k(10));
        draw(Common::LooseBar { title }, bar, PLAIN);
        draw(Common::LooseClose, box_at(x + k(12), y + border + (title - bh) / 2, bw, bh), s);
    }

    // galleries with their tiles
    let y = y + k(86);
    let tile = (k(44), k(44));
    let pad = shape.gallery_pad;
    for (g, (open, tiles)) in [(false, [PLAIN, State::HOT, State::SELECTED]), (true, [State::SELECTED.with(State::FOCUSED), State::HOT.with(State::SELECTED), State::DISABLED])].into_iter().enumerate() {
        let x = k(12) + g as i32 * k(176);
        let frame = box_at(x, y, 3 * tile.0 + 4 * pad, tile.1 + 2 * pad);
        draw(Common::Gallery { open }, frame, PLAIN);
        for (i, s) in tiles.into_iter().enumerate() {
            draw(Common::GalleryTile, box_at(x + pad + i as i32 * (tile.0 + pad), y + pad, tile.0, tile.1), s);
        }
    }
}

/// The chosen tab and what it opens are one surface: down a column through the tab into the ribbon no pixel stands out
/// from the one above it, as a line would.
///
/// # Panics
/// When there is a line.
pub fn assert_seam(style: &dyn Style) {
    let scale = style.tuning().scale;
    let k = |v: i32| scale.px(v);
    let tab = scale.px(style.size(Size::Tab));
    let foot = k(6) + tab;
    let colors = style.default_colors();
    for over in [false, true] {
        let image = shot(k(120), foot + k(30), style.color(ColorRole::Window), |t| {
            style.draw(t, Part::Common(Common::Ribbon { over }), [0, foot - scale.stroke(1), k(120), foot + k(24)], State::ACTIVE, colors);
            style.draw(t, Part::Common(Common::Tab(Place::Middle)), [k(40), k(6), k(88), foot], State::SELECTED.with(State::ACTIVE), colors);
        });
        let channel = |c: u32, s: u32| (c >> s & 0xFF) as i32;
        for x in [k(48), k(64), k(78)] {
            for y in k(6) + tab / 2..foot + k(8) {
                let (a, b) = (image.at(x, y - 1), image.at(x, y));
                let step = [0, 8, 16].into_iter().map(|s| (channel(a, s) - channel(b, s)).abs()).max().unwrap_or(0);
                assert!(step <= 6, "{} over {over}: a line at {x},{y}: {a:06X} then {b:06X}", style.name());
            }
        }
    }
}

/// The pixels of `r` as text, a row a line, with the letter that `key` gives to each colour.
pub fn letters(image: &Shot, r: Rect, key: &[(u32, char)]) -> Vec<String> {
    (r[1]..r[3]).map(|y| (r[0]..r[2]).map(|x| key.iter().find(|k| k.0 == image.at(x, y)).map_or('?', |k| k.1)).collect()).collect()
}
