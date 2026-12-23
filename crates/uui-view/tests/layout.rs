// SPDX-License-Identifier: MPL-2.0

//! Rectangles against the ones worked out by hand from CSS. A letter of the
//! body text is 6 wide and its line 18 high.

use uui_controls::Button;
use uui_core::{Flex, Rect, Scale, Size, Ui, Widget};
use uui_testkit::{Plain, ui};
use uui_view::prelude::*;
use uui_view::{Div, Ids, Len};

fn tree(size: (i32, i32), root: impl Widget) -> Ui {
    ui(Box::<Plain>::default(), Box::<Plain>::default(), size, root)
}

/// Lays a box out over a window and gives the tree.
fn lay(size: (i32, i32), view: Div) -> (Ui, Ids) {
    // a box alone in the window takes all of it
    let mut ui = tree(size, Flex::column().align(uui_core::Align::Stretch));
    let root = ui.root();
    let ids = view.build_ids(&mut ui, root);
    ui.layout();
    (ui, ids)
}

/// Rectangles of `("k", 0)`, `("k", 1)`...
fn kids(size: (i32, i32), view: Div) -> Vec<Rect> {
    let (ui, ids) = lay(size, view);
    (0..).map_while(|i| ids.find(("k", i))).map(|id| ui.rect(id)).collect()
}

fn k(i: usize) -> Div {
    div().id(("k", i))
}

#[test]
fn grow_shares_what_is_free() {
    // 300 - 40 - 2 gaps of 8 = 244 free over 1 + 3 shares
    let r = kids((300, 100), h_flex().gap_2().h(50).items_stretch().child(k(0).w(40)).child(k(1).flex_grow(1)).child(k(2).flex_grow(3)));
    assert_eq!(r, [[0, 0, 40, 50], [48, 0, 109, 50], [117, 0, 300, 50]]);
}

#[test]
fn grow_starts_from_the_contents_and_flex_1_from_nothing() {
    // "aaaa" is 24 wide, "aa" 12
    let two = |s: fn(Div) -> Div| kids((136, 50), h_flex().child(s(k(0)).child("aaaa")).child(s(k(1)).child("aa")));
    assert_eq!(two(|d| d.flex_auto()), [[0, 0, 74, 18], [74, 0, 136, 18]]);
    assert_eq!(two(|d| d.flex_1()), [[0, 0, 68, 18], [68, 0, 136, 18]]);
}

#[test]
fn shrink_follows_the_size_and_the_share() {
    // 100 too much; weights 200 and 2 * 100: 50 each
    let r = kids((200, 50), h_flex().child(k(0).w(200).h(10)).child(k(1).w(100).h(10).flex_shrink(2)));
    assert_eq!([r[0][2], r[1][2] - r[1][0]], [150, 50]);
    let r = kids((200, 50), h_flex().child(k(0).w(200).h(10)).child(k(1).w(100).h(10).flex_shrink_0()));
    assert_eq!([r[0][2], r[1][2] - r[1][0]], [100, 100]);
}

#[test]
fn a_limit_gives_the_rest_to_the_others() {
    // 100 each; the first stops at 60 and the others share its 40
    let r = kids((300, 50), h_flex().child(k(0).flex_1().max_w(60).h(9)).child(k(1).flex_1().h(9)).child(k(2).flex_1().h(9)));
    assert_eq!(r.iter().map(|r| r[2] - r[0]).collect::<Vec<_>>(), [60, 120, 120]);
    // the second needs 180, and leaves 60 to each of the others
    let r = kids((300, 50), h_flex().child(k(0).flex_1().h(9)).child(k(1).flex_1().min_w(180).h(9)).child(k(2).flex_1().h(9)));
    assert_eq!(r.iter().map(|r| r[2] - r[0]).collect::<Vec<_>>(), [60, 180, 60]);
}

#[test]
fn a_box_does_not_break_a_word_unless_told() {
    // "aaaaaaaaaa" is 60 wide and gets 50
    let r = kids((100, 50), h_flex().child(k(0).flex_1().child("aaaaaaaaaa")).child(k(1).flex_1().child("a")));
    assert_eq!(r.iter().map(|r| r[2] - r[0]).collect::<Vec<_>>(), [60, 40]);
    let r = kids((100, 50), h_flex().child(k(0).flex_1().min_w_0().child("aaaaaaaaaa")).child(k(1).flex_1().child("a")));
    assert_eq!(r.iter().map(|r| r[2] - r[0]).collect::<Vec<_>>(), [50, 50]);
    let r = kids((100, 50), h_flex().child(k(0).truncate().child("aaaaaaaaaa bbbbbbbbbb")).child(k(1).flex_none().w(70).h(9)));
    assert_eq!(r[0], [0, 0, 30, 18]);
}

#[test]
fn shares_of_the_container_are_of_its_contents() {
    // 220 - 2 * 10 = 200
    let r = kids((220, 300), div().p(10).child(k(0).w_1_2().h(9)).child(k(1).w_1_3().h(9)).child(k(2).w_full().h(9)).child(k(3).w(fraction(3, 8)).h(9)));
    assert_eq!(r.iter().map(|r| r[2] - r[0]).collect::<Vec<_>>(), [100, 66, 200, 75]);
    // of a height only when it is known
    let r = kids((220, 300), div().child(div().h(80).child(k(0).h_1_2())).child(div().child(k(1).h_1_2().child("a"))));
    assert_eq!([r[0][3] - r[0][1], r[1][3] - r[1][1]], [40, 18]);
}

#[test]
fn a_row_that_wraps() {
    let boxes = |n: usize, d: Div| (0..n).fold(d, |d, i| d.child(k(i).w(60).h(10 + 10 * i as i32)));
    // two in a line of 130: 60 + 10 + 60
    let r = kids((130, 200), boxes(3, div().flex_row().flex_wrap().items_start().gap(10)));
    assert_eq!(r, [[0, 0, 60, 10], [70, 0, 130, 20], [0, 30, 60, 60]]);
    // in a height of 100, the lines (20, 30 and 10 between) leave 40
    let r = kids((130, 200), boxes(3, div().flex_row().flex_wrap().items_start().content_between().gap(10).h(100)));
    assert_eq!(r[2], [0, 70, 60, 100]);
    let r = kids((130, 200), boxes(3, div().flex_row().flex_wrap().items_start().content_center().gap(10).h(100)));
    assert_eq!([r[0][1], r[2][1]], [20, 50]);
    // and grows each to 40 and 50
    let r = kids((130, 200), boxes(3, div().flex_row().flex_wrap().items_end().gap(10).h(100)));
    assert_eq!([r[0], r[2]], [[0, 30, 60, 40], [0, 70, 60, 100]]);
}

#[test]
fn along_and_across() {
    let row = |s: fn(Div) -> Div| kids((100, 40), s(div().flex_row().h(40)).child(k(0).w(20).h(10)).child(k(1).w(20).h(10))).iter().map(|r| (r[0], r[1])).collect::<Vec<_>>();
    assert_eq!(row(|d| d), [(0, 0), (20, 0)]);
    assert_eq!(row(|d| d.justify_end().items_end()), [(60, 30), (80, 30)]);
    assert_eq!(row(|d| d.justify_center().items_center()), [(30, 15), (50, 15)]);
    assert_eq!(row(|d| d.justify_between()), [(0, 0), (80, 0)]);
    assert_eq!(row(|d| d.justify_around()), [(15, 0), (65, 0)]);
    assert_eq!(row(|d| d.justify_evenly()), [(20, 0), (60, 0)]);
    assert_eq!(row(|d| d.flex_row_reverse()), [(80, 0), (60, 0)]);
    let r = kids((100, 40), div().flex_row().h(40).items_end().child(k(0).w(20).h(10).self_start()).child(k(1).w(20).self_stretch()).child(k(2).w(20).h(10).self_center()));
    assert_eq!(r, [[0, 0, 20, 10], [20, 0, 40, 40], [40, 15, 60, 25]]);
}

#[test]
fn margins_and_automatic_ones() {
    let r = kids((100, 60), h_flex().h(40).child(k(0).w(20).h(10).ml(5).mt(8)).child(k(1).w(20).h(10).ml_auto().mr(3)));
    // the first is centred with its margin: (40 - 18) / 2 + 8
    assert_eq!(r, [[5, 19, 25, 29], [77, 15, 97, 25]]);
    // a block in the middle of a wider one
    assert_eq!(kids((100, 60), div().child(k(0).max_w(40).mx_auto().child("aaaaa aaaaa"))), [[30, 0, 70, 36]]);
    // negative
    assert_eq!(kids((100, 60), div().p(10).child(k(0).mx(-10).h(5))), [[0, 10, 100, 15]]);
}

#[test]
fn absolute_ones_leave_the_flow() {
    let (ui, ids) = lay((200, 200), div().child(
        div().id("box").relative().border(2).p(10).h(100).w(150)
            .child(k(0).absolute().top(4).right(6).w(20).h(12))
            .child(k(1).absolute().inset_0())
            .child(k(2).absolute().left_1_2().bottom(-5).child("ab"))
            .child(k(3).h(7)),
    ));
    let r = |i| ui.rect(ids.get(("k", i)));
    // the box is 0..150 by 0..100, and inside its border 2..148 by 2..98
    assert_eq!(r(0), [122, 6, 142, 18]);
    assert_eq!(r(1), [2, 2, 148, 98]);
    assert_eq!(r(2), [2 + 73, 98 + 5 - 18, 2 + 73 + 12, 103]);
    assert_eq!(r(3), [12, 12, 138, 19]);
}

#[test]
fn a_column_with_a_part_that_takes_the_rest() {
    let page = |rows: i32| {
        div().flex_col().h_full().child(k(0).h(20).flex_none()).child(k(1).flex_1().min_h_0().overflow_y_scroll().child(k(2).h(rows))).child(k(3).h(10).flex_none())
    };
    // the host is a window of 100 by 120
    let mut ui = tree((100, 120), uui_core::Stack);
    let root = ui.root();
    let ids = page(400).build_ids(&mut ui, root);
    ui.layout();
    let r: Vec<Rect> = (0..4).map(|i| ui.rect(ids.get(("k", i)))).collect();
    assert_eq!([r[0], r[1], r[3]], [[0, 0, 100, 20], [0, 20, 100, 110], [0, 110, 100, 120]]);
    // the contents keep their height, beside a bar of 15
    assert_eq!(r[2], [0, 20, 85, 420]);
    assert!(ui.wheel(50, 50, 30));
    ui.layout();
    assert_eq!(ui.rect(ids.get(("k", 2))), [0, -10, 85, 390]);
}

#[test]
fn nested_boxes_ask_for_what_they_hold() {
    // a row at the end of another is as wide as its contents, spacer and all
    let r = kids((200, 60), h_flex().justify_between().child(k(0).flex().gap_1().child(div().flex_1()).child("aa").child("bbb")).child(k(1).child("c")));
    assert_eq!([r[0][2] - r[0][0], r[1][0]], [4 + 12 + 4 + 18, 194]);
    // a text breaks inside two levels of padding, and all of it is as high
    let (ui, ids) = lay((100, 200), div().id("out").p(10).child(div().p(10).child(div().id("t").child("aaaa bbbb cccc"))));
    assert_eq!(ui.rect(ids.get("t")), [20, 20, 80, 56]);
    assert_eq!(ui.rect(ids.get("out")), [0, 0, 100, 76]);
}

#[test]
fn components_and_measures_of_the_theme() {
    // a button of 26 by at least 60, which does not shrink
    let r = kids((100, 60), h_flex().child(k(0).flex_1().child("aaaa aaaa aaaa")).child(Button::new("OK").id(("k", 1))));
    assert_eq!(r, [[0, 0, 40, 54], [40, 14, 100, 40]]);
    // a component told to grow
    let r = kids((200, 60), h_flex().child(Button::new("OK").id(("k", 0)).grow(1)).child(k(1).w(50).h(9)));
    assert_eq!(r[0], [0, 0, 150, 26]);
    // Size::CardPad is 13 and Size::Gap 8
    let r = kids((200, 90), div().flex_col().p(Size::CardPad).gap(Size::Gap).child(k(0).h(5)).child(k(1).h(Size::Button)));
    assert_eq!(r, [[13, 13, 187, 18], [13, 26, 187, 52]]);
}

#[test]
fn a_box_in_a_container_of_another_kind() {
    let mut ui = tree((200, 200), Flex::column().pad(10).gap(10));
    let root = ui.root();
    let ids = div().id("a").w(50).mx_auto().h(20).build_ids(&mut ui, root);
    let b = div().child("ab").build(&mut ui, root);
    let c = div().flex_1().build(&mut ui, root);
    let d = div().hidden().h(40).build(&mut ui, root);
    ui.layout();
    assert_eq!([ui.rect(ids.get("a")), ui.rect(b)], [[75, 10, 125, 30], [10, 40, 190, 58]]);
    // it grows as a child of the column; the hidden one leaves its gap
    assert_eq!([ui.rect(c), ui.rect(d)], [[10, 68, 190, 180], [0; 4]]);
}

#[test]
fn hidden_and_invisible() {
    let r = |s: fn(Div) -> Div| {
        let (ui, ids) = lay((100, 50), h_flex().child(s(k(0)).child("aa")).child(k(1).child("b")));
        [ui.rect(ids.get(("k", 0))), ui.rect(ids.get(("k", 1)))]
    };
    assert_eq!(r(|d| d), [[0, 0, 12, 18], [12, 0, 18, 18]]);
    assert_eq!(r(|d| d.hidden()), [[0; 4], [0, 0, 6, 18]]);
    assert_eq!(r(|d| d.invisible()), [[0; 4], [12, 0, 18, 18]]);
}

#[test]
fn each_measure_is_converted_once() {
    let mut ui = tree((300, 150), uui_core::Stack);
    let root = ui.root();
    let ids = div().p(5).child(div().flex_row().gap(3).child(k(0).w(21).h(7)).child(k(1).flex_1().h(7)).child(k(2).w_1_2().h(7))).build_ids(&mut ui, root);
    ui.set_scale(Scale::ratio(3, 2));
    ui.resize(300, 150);
    ui.layout();
    // 5 -> 8, 21 -> 32, 3 -> 5, 7 -> 11; of the 284 left one has half
    let r: Vec<Rect> = (0..3).map(|i| ui.rect(ids.get(("k", i)))).collect();
    assert_eq!(r, [[8, 8, 40, 19], [45, 8, 145, 19], [150, 8, 292, 19]]);
}

#[test]
fn the_window_chooses_the_arrangement() {
    let mut ui = tree((600, 200), uui_core::Stack);
    let root = ui.root();
    // in any order in the source
    let ids = div().lg(|s| s.gap(20)).sm(|s| s.flex_row().gap(10)).flex_col().gap(2)
        .child(k(0).w(30).h(5)).child(k(1).w(30).h(5).hidden().sm(|s| s.block())).child(k(2).w(30).h(5))
        .build_ids(&mut ui, root);
    let mut at = |w: i32, scale: Scale| {
        ui.set_scale(scale);
        ui.resize(w, 200);
        ui.layout();
        [1, 2].map(|i| ui.rect(ids.get(("k", i)))).map(|r| (r[0], r[1]))
    };
    assert_eq!(at(600, Scale::ONE), [(0, 0), (0, 7)]);
    assert_eq!(at(640, Scale::ONE), [(40, 0), (80, 0)]);
    assert_eq!(at(1024, Scale::ONE), [(50, 0), (100, 0)]);
    // 1024 pixels are 683 logical ones
    assert_eq!(at(1024, Scale::ratio(3, 2)), [(60, 0), (120, 0)]);
}

#[test]
fn a_length_keeps_its_value() {
    assert_eq!(Len::px(9000), Len::px(8191));
    assert_ne!(Len::from(Size::Gap), Len::from(Size::CardPad));
    assert_eq!(fraction(2, 4), fraction(1, 2));
    assert_eq!(fraction(1, 0), fraction(0, 1));
}

/// Widths of the rectangles.
fn widths(r: &[Rect]) -> Vec<i32> {
    r.iter().map(|r| r[2] - r[0]).collect()
}

#[test]
fn no_item_of_a_line_gets_under_its_longest_word() {
    // the second needs 60, and that leaves the first 40 of its 48
    let r = kids((300, 60), div().child(h_flex().w(100).child(k(0).child("Settings")).child(k(1).flex_1().child("aaaaaaaaaa"))));
    assert_eq!(r, [[0, 0, 48, 18], [48, 0, 108, 18]]);
    // three in a chain, each held up only after the one before it was: 66, 96
    // and 60 in 120, of words of 24, 90 and 60
    let r = kids((300, 60), div().child(h_flex().w(120).child(k(0).child("aaaa bbbbbb")).child(k(1).child("bbbbbbbbbbbbbbb")).child(k(2).flex_1().child("aaaaaaaaaa"))));
    assert_eq!(widths(&r), [36, 90, 60]);
}

#[test]
fn a_basis_does_not_break_a_word() {
    assert_eq!(kids((300, 60), h_flex().child(k(0).flex_basis(10).child("aaaaaaaaaa"))), [[0, 0, 60, 18]]);
    assert_eq!(kids((100, 60), h_flex().child(k(0).flex_none().flex_basis(fraction(1, 4)).child("aaaaaaaaaa"))), [[0, 0, 60, 18]]);
    assert_eq!(kids((300, 60), h_flex().child(k(0).flex_basis(10).min_w_0().h(9).child("aaaaaaaaaa"))), [[0, 0, 10, 9]]);
    // no more than the size it was given
    assert_eq!(kids((300, 60), h_flex().child(k(0).flex_basis(10).w(30).h(9).child("aaaaaaaaaa"))), [[0, 0, 30, 9]]);
    // and the height of a column, known or not
    for h in [None, Some(90)] {
        let page = v_flex().when_some(h, |d, h| d.h(h)).child(k(0).flex_basis(5).child("a"));
        assert_eq!(kids((100, 200), page), [[0, 0, 100, 18]]);
    }
}

#[test]
fn boxes_that_share_a_line_wrap_when_their_words_do_not_fit() {
    let r = kids((300, 200), div().child((0..3).fold(div().flex().flex_wrap().w(100), |d, i| d.child(k(i).flex_1().child("aaaaaaaaaa")))));
    assert_eq!(r, [[0, 0, 100, 18], [0, 18, 100, 36], [0, 36, 100, 54]]);
    let r = kids((300, 200), div().child((0..3).fold(div().flex().flex_wrap().w(130), |d, i| d.child(k(i).flex_1().child("aaaaaaaaaa")))));
    assert_eq!(r, [[0, 0, 65, 18], [65, 0, 130, 18], [0, 18, 130, 36]]);
}

#[test]
fn margins_keep_their_side_in_a_reversed_row() {
    let two = |row: Div, first: Div| kids((300, 200), row.child(first.w(50).h(9)).child(k(1).w(50).h(9)));
    let x = |r: Vec<Rect>| [r[0][0], r[1][0]];
    assert_eq!(x(two(div().flex_row_reverse(), k(0).ml(20))), [250, 180]);
    assert_eq!(x(two(div().flex_row_reverse(), k(0).mr(20))), [230, 180]);
    assert_eq!(x(two(div().flex_row_reverse(), k(0).mr_auto())), [50, 0]);
    assert_eq!(x(two(div().flex_row_reverse(), k(0).ml_auto())), [250, 0]);
    let y = |r: Vec<Rect>| [r[0][1], r[1][1]];
    assert_eq!(y(two(div().flex_col_reverse().h(100), k(0).mt(20))), [91, 62]);
    assert_eq!(y(two(div().flex_col_reverse().h(100), k(0).mb(20))), [71, 62]);
}

#[test]
fn a_share_of_a_height_that_comes_from_the_contents() {
    // built straight into another container, and out of the flow
    let (ui, ids) = lay((300, 200), div().id("out").child(k(0).h_1_2().child("aa")));
    assert_eq!([ui.rect(ids.get("out"))[3], ui.rect(ids.get(("k", 0)))[3]], [18, 18]);
    let (ui, ids) = lay((300, 200), div().h(100).child(div().id("out").absolute().top(0).child(k(0).h_1_2().child("aa"))));
    assert_eq!([ui.rect(ids.get("out"))[3], ui.rect(ids.get(("k", 0)))[3]], [18, 18]);
    // but that of both its edges, or of a container that chooses it, is known
    let r = kids((300, 200), div().h(100).child(div().absolute().inset_0().child(k(0).h_1_2().child("aa"))));
    assert_eq!(r, [[0, 0, 300, 50]]);
    let mut ui = tree((300, 200), uui_core::Stack);
    let root = ui.root();
    let ids = div().child(k(0).h_1_2().child("aa")).build_ids(&mut ui, root);
    ui.layout();
    assert_eq!(ui.rect(ids.get(("k", 0))), [0, 0, 300, 100]);
}

#[test]
fn an_absolute_box_is_centred_by_its_margins() {
    let one = |d: Div| kids((300, 200), div().child(div().w(200).h(100).child(d)))[0];
    let small = || k(0).absolute().size(20);
    assert_eq!(one(small().inset_0().m_auto()), [90, 40, 110, 60]);
    assert_eq!(one(small().inset_0().ml_auto()), [180, 0, 200, 20]);
    assert_eq!(one(small().inset_0().mr(10).ml_auto()), [170, 0, 190, 20]);
    // a limit leaves room for them too, and no size leaves none
    assert_eq!(one(k(0).absolute().inset_0().h(20).max_w(40).mx_auto()), [80, 0, 120, 20]);
    assert_eq!(one(k(0).absolute().inset_0().m_auto()), [0, 0, 200, 100]);
    // wider than there is: it starts at the left
    assert_eq!(one(small().w(240).inset_0().m_auto()), [0, 40, 240, 60]);
    // without the distances there is nothing to share
    assert_eq!(one(small().m_auto()), [0, 0, 20, 20]);
}

#[test]
fn an_absolute_box_with_no_distance_stays_where_it_would_be() {
    let one = |d: Div| kids((300, 200), div().child(d.w(200).h(100)))[0];
    let small = || k(0).absolute().size(20);
    assert_eq!(one(div().p(5).child(div().h(30).mb(4)).child(small().mt(3)).child(div().h(30))), [5, 42, 25, 62]);
    // in a row or a column, as if it were the only one
    let other = || div().w(50).h(9);
    assert_eq!(one(h_flex().justify_center().child(other()).child(small())), [90, 40, 110, 60]);
    assert_eq!(one(h_flex().justify_between().items_end().p(5).child(other()).child(small())), [5, 75, 25, 95]);
    assert_eq!(one(v_flex().justify_end().child(other()).child(small().self_center())), [90, 80, 110, 100]);
    assert_eq!(one(div().flex_row_reverse().child(small().mr(7))), [173, 0, 193, 20]);
    assert_eq!(one(div().flex_col_reverse().child(small())), [0, 80, 20, 100]);
    // one distance alone leaves the other axis there
    assert_eq!(one(h_flex().justify_center().child(small().top(3))), [90, 3, 110, 23]);
}

#[test]
fn a_share_told_with_the_name_of_components() {
    let r = kids((300, 60), h_flex().child(div().h(9).id(("k", 0)).grow(1)).child(k(1).w(10).h(9)));
    assert_eq!(r, [[0, 0, 290, 9], [290, 0, 300, 9]]);
    let mut ui = tree((100, 90), Flex::column());
    let root = ui.root();
    let ids = v_flex().child(IntoElement::grow(div(), 1).id(("k", 0))).h(50).build_ids(&mut ui, root);
    ui.layout();
    assert_eq!(ui.rect(ids.get(("k", 0))), [0, 0, 100, 50]);
}

#[test]
fn the_outermost_box_hides_too() {
    let hide = |s: fn(Div) -> Div| {
        let mut ui = tree((300, 100), Flex::column());
        let root = ui.root();
        let ids = s(div().id(("k", 0))).command(1).child(k(1).child("abc")).build_ids(&mut ui, root);
        let after = div().child("b").build(&mut ui, root);
        ui.layout();
        (ui, ids, after)
    };
    let seen = |ui: &mut Ui| (ui.access().iter().map(|n| n.access.name.clone()).collect::<Vec<_>>(), ui.tab_order().len());
    let both = (vec!["abc".to_string(), "b".to_string()], 1);
    let last = (vec!["b".to_string()], 0);
    let (mut ui, ids, after) = hide(|d| d.hidden());
    assert_eq!((seen(&mut ui), ui.rect(after)[1]), (last.clone(), 0));
    // shown and hidden after
    assert!(restyle(&mut ui, ids.root, |s| s.block()));
    ui.layout();
    assert_eq!((seen(&mut ui), ui.rect(after)[1]), (both.clone(), 18));
    restyle(&mut ui, ids.root, |s| s.hidden());
    ui.layout();
    assert_eq!((seen(&mut ui), ui.rect(after)[1]), (last.clone(), 0));
    // the app hid it by itself: another arrangement does not show it
    restyle(&mut ui, ids.root, |s| s.block());
    ui.set_visible(ids.root, false);
    restyle(&mut ui, ids.root, |s| s.flex_row());
    ui.layout();
    assert_eq!(seen(&mut ui), last);
    // this one keeps its space
    let (mut ui, ids, after) = hide(|d| d.invisible().bg(rgb(0)));
    assert_eq!((seen(&mut ui), ui.rect(after)[1]), (last.clone(), 18));
    let black = |ui: &mut Ui| uui_testkit::shot_ui(ui, (300, 100)).at(200, 9) == 0;
    assert!(!black(&mut ui));
    ui.pointer_move(200, 9);
    assert_eq!(ui.cursor(), uui_core::Cursor::Arrow);
    restyle(&mut ui, ids.root, |s| s.visible());
    assert!(black(&mut ui));
    assert_eq!(seen(&mut ui), both);
    restyle(&mut ui, ids.root, |s| s.invisible());
    ui.layout();
    assert!(!black(&mut ui));
    assert_eq!((seen(&mut ui), ui.rect(after)[1], ui.rect(ids.get(("k", 1)))), (last, 18, [0; 4]));
}
