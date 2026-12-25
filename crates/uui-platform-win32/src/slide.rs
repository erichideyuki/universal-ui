// SPDX-License-Identifier: MPL-2.0

//! Moving pixels of a window on the screen.

use uui_core::shape::{intersect, is_empty};
use uui_core::{Rect, Slide};

use crate::win::*;

fn moved(r: Rect, by: (i32, i32)) -> Rect {
    [r[0] + by.0, r[1] + by.1, r[2] + by.0, r[3] + by.1]
}

/// Something of another window may be drawn where this one is, and would go along; or what `ScrollDC`
/// answers cannot be used.
fn is_shared(hwnd: Handle) -> bool {
    let place = |of: Handle| {
        let mut r = [0; 4];
        // SAFETY: writes one rectangle.
        unsafe { GetWindowRect(of, &mut r) };
        r
    };
    // SAFETY: only asks.
    unsafe {
        // `GW_CHILD`; `GWL_EXSTYLE` and `WS_EX_LAYOUTRTL`: what `ScrollDC` answers there is not from left to right
        if GetWindow(hwnd, 5) != 0 || GetWindowLongW(hwnd, -20) & 0x0040_0000 != 0 {
            return true;
        }
        let (own, mut at) = (place(hwnd), hwnd);
        // it, and each child window it is in
        while at != 0 && GetWindowLongW(at, -16) & 0x4000_0000 != 0 {
            // without `WS_CLIPSIBLINGS` those over it are on its DC, and with it still one with `WS_EX_TRANSPARENT`
            let clips = GetWindowLongW(at, -16) & 0x0400_0000 != 0;
            // `GW_HWNDPREV`
            let mut over = GetWindow(at, 3);
            while over != 0 {
                if (!clips || GetWindowLongW(over, -20) & 0x20 != 0) && IsWindowVisible(over) != 0 && !is_empty(intersect(own, place(over))) {
                    return true;
                }
                over = GetWindow(over, 3);
            }
            at = parent_of(at);
        }
    }
    false
}

/// Moves pixels on `dc`, that of a window from `GetDC`, whose corner is at `origin` in the
/// coordinates of the slide. What has to be painted for it, besides what came in, goes to `damage`.
///
/// What is there already is painted next, so nothing moves to it: the screen is seen, and those pixels
/// would change twice.
///
/// `ScrollDC` and not `ScrollWindowEx`: it moves what is on the DC that is painted next, with the same
/// clip, and touches no caret, child window or update region.
pub fn slide(hwnd: Handle, dc: Handle, s: &Slide, origin: (i32, i32), damage: &mut Vec<Rect>) {
    let by = (s.dx, s.dy);
    let area = moved(s.area, (-origin.0, -origin.1));
    let to = intersect(area, moved(area, by));
    let painted: Vec<Rect> = damage.iter().map(|d| intersect(moved(*d, (-origin.0, -origin.1)), to)).filter(|r| !is_empty(*r)).collect();
    let mut add = |r: Rect| {
        let r = moved(intersect(r, to), origin);
        if !is_empty(r) && !damage.iter().any(|d| intersect(*d, r) == r) {
            damage.push(r);
        }
    };
    // SAFETY: writes one rectangle. `SIMPLEREGION`
    let shows_whole = || unsafe {
        let mut shown = [0; 4];
        GetClipBox(dc, &mut shown) == 2 && intersect(shown, area) == area
    };
    let mut lost = [0; 4];
    let moves = if is_shared(hwnd) {
        false
    } else if painted.is_empty() {
        // SAFETY: writes one rectangle.
        unsafe { ScrollDC(dc, s.dx, s.dy, &area, &area, 0, &mut lost) != 0 }
    } else {
        // `ScrollDC` would take what it may not write as lost: where it was to go would be painted too. A copy does not
        // tell what is under another window, so nothing may be
        shows_whole() && {
            // SAFETY: a copy in one DC, whose clip is given back as it was. `SRCCOPY`
            let copied = unsafe {
                let saved = SaveDC(dc);
                for r in painted {
                    ExcludeClipRect(dc, r[0], r[1], r[2], r[3]);
                }
                let copied = BitBlt(dc, to[0], to[1], to[2] - to[0], to[3] - to[1], dc, to[0] - by.0, to[1] - by.1, 0x00CC_0020) != 0;
                RestoreDC(dc, saved);
                copied
            };
            copied && shows_whole()
        }
    };
    if !moves {
        return add(to);
    }
    // the bounds of what came in and of what came from where the window does not show, under another one
    add(lost);
    // what the system still has to ask for was old, and went along. Windows 11 counts it in `lost`, which is
    // not promised. It is asked after the move: what another window uncovers meanwhile counts
    let mut waits = [0; 4];
    // SAFETY: the same.
    if unsafe { GetUpdateRect(hwnd, &mut waits, 0) } != 0 {
        add(moved(waits, by));
    }
}

#[cfg(test)]
mod tests {
    //! On real windows, on the screen where that is needed and then with no opacity at all: nothing
    //! of them is seen, and the pointer goes through.

    use std::ptr::null;

    use super::*;
    use crate::blit;

    #[link(name = "user32")]
    unsafe extern "system" {
        fn SetLayeredWindowAttributes(hwnd: Handle, key: u32, alpha: u8, flags: u32) -> i32;
        fn ValidateRect(hwnd: Handle, rect: *const Rect) -> i32;
    }
    const SIZE: (i32, i32) = (120, 90);
    const POPUP: u32 = 0x9000_0000;
    const CHILD: u32 = 0x5000_0000;
    const CLIP_SIBLINGS: u32 = 0x0400_0000;
    const CLIP_CHILDREN: u32 = 0x0200_0000;
    const CLEAR: u32 = 0x0008_0020;

    struct Own(Handle);

    impl Drop for Own {
        fn drop(&mut self) {
            // SAFETY: made by the test.
            unsafe { DestroyWindow(self.0) };
        }
    }

    fn window(parent: Handle, extended: u32, style: u32, at: (i32, i32), size: (i32, i32)) -> Own {
        of_class(0, parent, extended, style, at, size)
    }

    fn of_class(class: u32, parent: Handle, extended: u32, style: u32, at: (i32, i32), size: (i32, i32)) -> Own {
        let extended = extended | if parent == 0 { 0x0800_0080 } else { 0 };
        let name = wide(&format!("UniversalUiSlide{class}"));
        // SAFETY: a window of this thread, never active.
        unsafe {
            RegisterClassW(&WndClassW { style: class, procedure: DefWindowProcW, class_extra: 0, window_extra: 0, instance: module(), icon: 0, cursor: 0, background: 0, menu: null(), name: name.as_ptr() });
            let hwnd = CreateWindowExW(extended, name.as_ptr(), null(), style, at.0, at.1, size.0, size.1, parent, 0, module(), null());
            // the DC of 0 is the screen
            assert_ne!(hwnd, 0);
            if extended & CLEAR == CLEAR {
                SetLayeredWindowAttributes(hwnd, 0, 0, 2);
            }
            Own(hwnd)
        }
    }

    /// Every pixel with a colour of its own.
    fn picture(seed: u32) -> Vec<u32> {
        (0..SIZE.0 * SIZE.1).map(|i| (i as u32 * 7919 + seed) & 0x00FF_FFFF | 1).collect()
    }

    fn put(hwnd: Handle, pixels: &[u32]) {
        // SAFETY: the DC of a window, given back.
        unsafe {
            let dc = GetDC(hwnd);
            blit(dc, [0, 0, SIZE.0, SIZE.1], pixels);
            ReleaseDC(hwnd, dc);
            ValidateRect(hwnd, null());
        }
    }

    /// What the window shows now; 0 where nothing does.
    fn seen(hwnd: Handle) -> Vec<u32> {
        // SAFETY: objects made here and gone at the end; the image has as many pixels.
        unsafe {
            let (dc, own) = (GetDC(hwnd), CreateCompatibleDC(0));
            let mut bits = std::ptr::null_mut();
            let image = CreateDIBSection(own, &BitmapInfo::new(SIZE.0, SIZE.1), 0, &mut bits, 0, 0);
            let old = SelectObject(own, image);
            BitBlt(own, 0, 0, SIZE.0, SIZE.1, dc, 0, 0, 0x00CC_0020);
            GdiFlush();
            let all = std::slice::from_raw_parts(bits, (SIZE.0 * SIZE.1) as usize).iter().map(|p| p & 0x00FF_FFFF).collect();
            SelectObject(own, old);
            DeleteObject(image);
            DeleteDC(own);
            ReleaseDC(hwnd, dc);
            all
        }
    }

    const AREA: Rect = [10, 20, 100, 80];

    /// Moves an area, and checks that all that is wrong after it is in the damage, or will be asked by
    /// the system. How many pixels, besides what came in, have to be painted; `None` where nothing shows.
    fn step(hwnd: Handle, by: (i32, i32), meanwhile: impl FnOnce()) -> Option<i32> {
        step_around(hwnd, by, &[], meanwhile)
    }

    /// The same with places that are painted next, which have to stay as they are until then.
    fn step_around(hwnd: Handle, by: (i32, i32), painted: &[Rect], meanwhile: impl FnOnce()) -> Option<i32> {
        let mut want = picture((by.1 + 99) as u32);
        put(hwnd, &want);
        let old = want.clone();
        let shows: Vec<bool> = seen(hwnd).iter().zip(&want).map(|p| p.0 == p.1).collect();
        meanwhile();
        let (mut damage, mut waits) = (painted.to_vec(), [0; 4]);
        let s = Slide { root: None, area: AREA, dx: by.0, dy: by.1 };
        // SAFETY: the DC of a window, given back; writes one rectangle.
        unsafe {
            let dc = GetDC(hwnd);
            slide(hwnd, dc, &s, (0, 0), &mut damage);
            GetUpdateRect(hwnd, &mut waits, 0);
            ReleaseDC(hwnd, dc);
        }
        uui_render_soft::slide(&mut want, SIZE.0 as usize, s.from(), s.dx, s.dy);
        let (now, to) = (seen(hwnd), intersect(AREA, moved(AREA, by)));
        for (i, (x, y)) in (0..SIZE.1).flat_map(|y| (0..SIZE.0).map(move |x| (x, y))).enumerate() {
            let at = |r: &Rect| (r[0]..r[2]).contains(&x) && (r[1]..r[3]).contains(&y);
            if shows[i] && painted.iter().any(at) {
                assert_eq!(format!("{:06x}", now[i]), format!("{:06x}", old[i]), "at {x}, {y}, moved {by:?}, painted next");
            }
            // where nothing came the old pixels stay or not: all of that is painted
            if shows[i] && !damage.iter().any(at) && !at(&waits) && (!at(&AREA) || at(&to)) {
                assert_eq!(format!("{:06x}", now[i]), format!("{:06x}", want[i]), "at {x}, {y}, moved {by:?}, to paint {damage:?}");
            }
        }
        shows.contains(&true).then(|| damage[painted.len()..].iter().map(|r| (r[2] - r[0]) * (r[3] - r[1])).sum())
    }

    const STEPS: [(i32, i32); 5] = [(0, -7), (0, 13), (5, 0), (-9, 0), (0, -59)];

    fn moves(hwnd: Handle) {
        STEPS.iter().for_each(|by| assert_eq!(step(hwnd, *by, || {}), Some(0), "{by:?}"));
        // what came in has two sides, and its bounds are all of it
        assert!(step(hwnd, (3, -4), || {}).is_some());
    }

    /// All that would move is painted.
    fn paints(hwnd: Handle) {
        for by in STEPS {
            let to = intersect(AREA, moved(AREA, by));
            assert_eq!(step(hwnd, by, || {}), Some((to[2] - to[0]) * (to[3] - to[1])), "{by:?}");
        }
    }

    fn top(extended: u32, style: u32) -> Own {
        window(0, CLEAR | extended, POPUP | style, (40, 40), SIZE)
    }

    #[test]
    fn a_window_moves_its_pixels() {
        moves(top(0, 0).0);
        // half out of the screen
        moves(window(0, CLEAR, POPUP, (-50, -40), SIZE).0);
        // `CS_OWNDC`, `CS_CLASSDC`, and `CS_PARENTDC` of a control
        moves(of_class(0x20, 0, CLEAR, POPUP, (40, 40), SIZE).0);
        moves(of_class(0x40, 0, CLEAR, POPUP, (40, 40), SIZE).0);
        for style in [0, CLIP_CHILDREN] {
            let form = top(0, style);
            moves(window(form.0, 0, CHILD, (0, 0), SIZE).0);
            moves(of_class(0x80, form.0, 0, CHILD, (0, 0), SIZE).0);
            // cut by what it is in: ten rows come from out of it, 80 pixels each
            let cut = window(form.0, 0, CHILD | CLIP_SIBLINGS, (-20, -30), SIZE);
            assert_eq!((step(cut.0, (0, -7), || {}), step(cut.0, (0, 13), || {})), (Some(0), Some(800)));
        }
    }

    /// A row under the pointer, a bar over the rows, all, and some that touch and go over each other.
    const PAINTED: [&[Rect]; 5] = [&[[0, 30, 120, 40]], &[[90, 0, 100, 90]], &[[10, 20, 100, 80]], &[[5, 25, 60, 33], [40, 30, 80, 70], [0, 0, 120, 20], [60, 25, 70, 40]], &[[20, 20, 30, 80], [50, 40, 60, 50], [50, 50, 60, 60]]];

    #[test]
    fn what_is_painted_next_does_not_change_before() {
        let hwnd = top(0, 0);
        for painted in PAINTED {
            for by in STEPS.into_iter().chain([(3, -4), (-3, -4), (3, 4), (-3, 4), (25, 0), (-25, 0), (25, 13), (-25, -13)]) {
                let more = step_around(hwnd.0, by, painted, || {});
                // what comes in on two sides may be told as all
                assert!(more == Some(0) || by.0 != 0 && by.1 != 0 && more.is_some(), "{painted:?}, {by:?}: {more:?}");
            }
        }
        // something is over a part of what would move: all is painted, once
        let form = top(0, 0);
        let list = window(form.0, 0, CHILD | CLIP_SIBLINGS, (0, 0), SIZE);
        assert_eq!(step_around(list.0, (0, 13), PAINTED[0], || {}), Some(0));
        let over = window(form.0, 0, CHILD | CLIP_SIBLINGS, (30, 30), (20, 20));
        // SAFETY: a window of the test goes to the front: SWP_NOSIZE | SWP_NOMOVE | SWP_NOACTIVATE.
        unsafe { SetWindowPos(over.0, 0, 0, 0, 0, 0, 0x13) };
        put(over.0, &picture(5));
        assert_eq!(step_around(list.0, (0, 13), PAINTED[0], || {}), Some(90 * (80 - 33)));
    }

    /// `WS_EX_COMPOSITED`, a usual way to have less flicker in Windows Forms. The system asks again for
    /// what was drawn on a DC when it is given back, but the pixels that were moved are right.
    #[test]
    fn so_does_one_that_the_system_paints_in_memory() {
        let form = top(0x0200_0000, 0);
        moves(form.0);
        let list = window(form.0, 0, CHILD | CLIP_SIBLINGS, (0, 0), SIZE);
        moves(list.0);
        let over = window(form.0, 0, CHILD | CLIP_SIBLINGS, (30, 30), (20, 20));
        // SAFETY: a window of the test goes to the front: SWP_NOSIZE | SWP_NOMOVE | SWP_NOACTIVATE.
        unsafe { SetWindowPos(over.0, 0, 0, 0, 0, 0, 0x13) };
        put(over.0, &picture(5));
        assert_eq!(step(list.0, (0, 13), || {}), Some(90 * (63 - 33)));
    }

    #[test]
    fn one_that_nobody_sees_has_nothing_to_move() {
        for hwnd in [window(0, 0, POPUP, (-9000, -8000), SIZE), window(0, 0, 0x8000_0000, (40, 40), SIZE)] {
            STEPS.iter().for_each(|by| assert_eq!(step(hwnd.0, *by, || {}), None));
        }
    }

    #[test]
    fn what_is_of_another_window_does_not_go_along() {
        let form = top(0, 0);
        let list = window(form.0, 0, CHILD | CLIP_SIBLINGS, (0, 0), SIZE);
        // it has a window in it
        paints(form.0);
        let over = window(form.0, 0, CHILD | CLIP_SIBLINGS, (30, 30), (20, 20));
        // SAFETY: a window of the test goes to the front: SWP_NOSIZE | SWP_NOMOVE | SWP_NOACTIVATE.
        unsafe { SetWindowPos(over.0, 0, 0, 0, 0, 0, 0x13) };
        put(over.0, &picture(5));
        // what comes from under the other one, up to what came in
        assert_eq!(step(list.0, (0, 13), || {}), Some(90 * (63 - 33)));
        // it goes away before the pixels move: what it left there is not ours
        assert_eq!(step(list.0, (0, -13), || drop(over)), Some(90 * (67 - 20)));
        moves(list.0);
        // behind another one, and drawn over it
        paints(window(form.0, 0, CHILD, (0, 0), SIZE).0);
    }

    /// The system does not take a window with `WS_EX_TRANSPARENT` out of the DC of those below it, nor
    /// one over a panel that does not ask for it.
    #[test]
    fn what_another_window_drew_over_it_does_not_go_along() {
        const TRANSPARENT: u32 = 0x20;
        for (extended, clip) in [(TRANSPARENT, CLIP_SIBLINGS), (0, 0)] {
            for deep in [false, true] {
                let form = top(0, 0);
                // over the list itself, or over the panel it is in
                let panel = window(form.0, 0, CHILD | if deep { clip } else { CLIP_SIBLINGS }, (0, 0), SIZE);
                let list = window(panel.0, 0, CHILD | if deep { CLIP_SIBLINGS } else { clip }, (0, 0), SIZE);
                let parent = if deep { form.0 } else { panel.0 };
                // one that is beside it is in nobody's way
                let over = window(parent, extended, CHILD | CLIP_SIBLINGS, (120, 30), (20, 20));
                // SAFETY: a window of the test: SWP_NOACTIVATE, and SWP_NOSIZE where it stays.
                let place = |x: i32, flags: u32| _ = unsafe { SetWindowPos(over.0, 0, x, 30, 0, 0, 0x11 | flags) };
                place(120, 0);
                moves(list.0);
                place(30, 0);
                for by in [(0, 13), (0, -7), (5, 0)] {
                    let to = intersect(AREA, moved(AREA, by));
                    let all = (to[2] - to[0]) * (to[3] - to[1]);
                    assert_eq!(step(list.0, by, || put(over.0, &picture(5))), Some(all), "{extended:x}, {deep}, {by:?}");
                }
                // hidden (SWP_HIDEWINDOW) after it drew there: the system asks for its place
                step(list.0, (0, 13), || {
                    put(over.0, &picture(5));
                    place(30, 0x80);
                });
                moves(list.0);
            }
        }
    }

    #[test]
    fn what_the_system_still_asks_for_goes_along() {
        let hwnd = top(0, 0);
        let ask = |r: Rect| {
            // SAFETY: a window of the test.
            move || _ = unsafe { InvalidateRect(hwnd.0, &r, 0) }
        };
        // old pixels go 7 up, and the bounds go down to what came in; those beside the area go nowhere
        assert_eq!(step(hwnd.0, (0, -7), ask([0, 40, 30, 50])), Some(90 * (73 - 33)));
        assert_eq!(step(hwnd.0, (0, -7), ask([0, 0, 120, 10])), Some(0));
        assert_eq!(step(hwnd.0, (0, 13), ask([0, 0, 120, 90])), Some(90 * (60 - 13)));
    }

    #[test]
    fn where_it_is_not_sure_all_is_painted() {
        // from right to left: the pixels of the test are not in their places, and nothing is looked at
        let hwnd = top(0x0040_0000, 0);
        let mut damage = Vec::new();
        slide(hwnd.0, 0, &Slide { root: None, area: AREA, dx: 0, dy: -7 }, (0, 0), &mut damage);
        assert_eq!(damage, [[10, 20, 100, 73]]);
    }

    /// A colour is the same everywhere on a screen of 16 or 8 bits: nothing is dithered in the copy,
    /// so pixels may move by any step.
    #[test]
    fn a_copy_to_fewer_colours_does_not_look_at_the_place() {
        for bits in [16u16, 8] {
            let mut info = [0u32; 10 + 256];
            info[..4].copy_from_slice(&[40, SIZE.0 as u32, SIZE.1.wrapping_neg() as u32, u32::from(bits) << 16 | 1]);
            // a palette with few of the colours
            (0..256).for_each(|i| info[10 + i] = (i as u32 * 0x0003_0511) & 0x00FF_FFFF);
            // SAFETY: objects made here and gone at the end; the structure has room for the palette, and
            // the image has as many bytes: its rows are a whole number of 4.
            let image = |pixels: &[u32]| unsafe {
                let (dc, mut data) = (CreateCompatibleDC(0), std::ptr::null_mut());
                let image = CreateDIBSection(dc, info.as_ptr().cast(), 0, &mut data, 0, 0);
                let old = SelectObject(dc, image);
                blit(dc, [0, 0, SIZE.0, SIZE.1], pixels);
                GdiFlush();
                let all = std::slice::from_raw_parts(data.cast::<u8>(), (SIZE.0 * SIZE.1) as usize * usize::from(bits / 8)).to_vec();
                SelectObject(dc, old);
                DeleteObject(image);
                DeleteDC(dc);
                all
            };
            let mut want = image(&picture(3));
            let mut moved = picture(3);
            let row = SIZE.0 as usize;
            // three to the right and five down
            for y in (5..SIZE.1 as usize).rev() {
                for x in (3..row).rev() {
                    moved[y * row + x] = moved[(y - 5) * row + x - 3];
                }
            }
            let (now, each) = (image(&moved), usize::from(bits / 8));
            for y in (5..SIZE.1 as usize).rev() {
                let from = (y - 5) * row * each;
                want.copy_within(from..from + (row - 3) * each, (y * row + 3) * each);
            }
            assert!(now == want && now.iter().any(|b| *b != now[0]), "{bits} bits");
        }
    }
}
