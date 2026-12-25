// SPDX-License-Identifier: MPL-2.0

//! A reader hears the same in both directions: the same nodes, in the same order, with the same words.

use uui_core::{AccessNode, Direction, Env, Flex, Ui};
use uui_docs::{Choice, EXAMPLES, THEMES, make};

fn told(example: usize, theme: usize, direction: Direction, width: i32) -> Vec<AccessNode> {
    let (style, frame) = make(&Choice { style: theme, frame: theme, ..Choice::default() });
    let mut ui = Ui::new(Env::new(style, frame, Box::<uui_text_web::WebText>::default()), Flex::column().pad(16).gap(12));
    let root = ui.root();
    _ = (EXAMPLES[example].build)(&mut ui, root);
    ui.set_direction(direction);
    ui.resize(width, 700);
    ui.access()
}

#[test]
fn a_reader_hears_the_same_in_both_directions() {
    for (example, e) in EXAMPLES.iter().enumerate() {
        for theme in (0..THEMES.len()).filter(|t| (example + t).is_multiple_of(3)) {
            for width in [e.size.0, 420] {
                let what = format!("{} in {} at {width}", e.id, THEMES[theme].id);
                let [ltr, rtl] = [Direction::Ltr, Direction::Rtl].map(|d| told(example, theme, d, width));
                assert_eq!(ltr.len(), rtl.len(), "{what}");
                for (a, b) in ltr.iter().zip(rtl) {
                    // on the other side, and nothing else
                    let r = b.rect;
                    assert!(a.rect == [0; 4] || a.rect == [width - r[2], r[1], width - r[0], r[3]], "{what}: {a:?} and {r:?}");
                    assert_eq!(*a, AccessNode { rect: a.rect, ..b }, "{what}");
                }
            }
        }
    }
}
