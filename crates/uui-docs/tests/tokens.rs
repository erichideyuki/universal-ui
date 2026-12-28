// SPDX-License-Identifier: MPL-2.0

//! What the Tokens page says of the tokens.

use uui_core::*;
use uui_docs::{Choice, THEMES, UNDRAWN, make, meanings};
use uui_testkit::every::{BACK, every_part};
use uui_testkit::marks::part_shot;

#[test]
fn every_token_says_what_it_is_for() {
    let all = meanings();
    for name in Token::all().map(Token::name) {
        let of = |n: &str| all.iter().find(|m| m.0 == n).map(|m| m.1.as_str());
        let meaning = of(&name).expect(&name);
        // more than the part that is the same for the whole group
        assert!(meaning.len() > 4 && !meaning.starts_with([':', ';']) && !meaning.ends_with(": "), "{name}: {meaning}");
        assert!(!meaning.contains(['\n', '\t', '`']), "{name}: {meaning}");
    }
}

fn material(dark: bool) -> Box<dyn Style> {
    let style = THEMES.iter().position(|t| t.id == "material").unwrap();
    make(&Choice { style, frame: style, dark, ..Choice::default() }).0
}

const STATES: [State; 13] = [
    State::NONE,
    State::ACTIVE,
    State::HOT,
    State::PUSHED,
    State::FOCUSED,
    State::OPEN,
    State::ERROR,
    State::DISABLED,
    State::CHECKED,
    State::SELECTED,
    State::CHECKED.with(State::HOT),
    State::CHECKED.with(State::DISABLED),
    State::CHECKED.with(State::ERROR),
];

/// Whether two themes give the same: every part, and what components read.
fn same(a: &dyn Style, b: &dyn Style) -> bool {
    let colors = |s: &dyn Style| ColorRole::ALL.iter().map(|r| s.color(*r)).collect::<Vec<_>>();
    colors(a) == colors(b)
        && STATES.iter().all(|&state| {
            a.side_icon(Common::SideItem, state) == b.side_icon(Common::SideItem, state)
                && every_part().into_iter().all(|part| {
                    let label = |s: &dyn Style| format!("{:?}", s.label(part, state, s.default_colors()));
                    label(a) == label(b) && part_shot(a, part, (48, 40), state, BACK) == part_shot(b, part, (48, 40), state, BACK)
                })
        })
}

/// The page marks the roles of Material that nothing draws: exactly those.
#[test]
fn the_undrawn_roles_are_the_ones_that_change_nothing() {
    const ODD: Option<Value> = Some(Value::Color(0x0012_F0A7));
    let plain = [false, true].map(material);
    let mut all = [false, true].map(material);
    for (plain, all) in plain.iter().zip(&mut all) {
        for name in UNDRAWN {
            assert!(all.set_token(name, ODD), "{name}");
        }
        assert!(same(&**plain, &**all));
    }
    for name in plain[0].own_tokens().into_iter().filter(|n| n.starts_with("md.sys.color.") && !UNDRAWN.contains(n)) {
        let drawn = [false, true].into_iter().zip(&plain).any(|(dark, plain)| {
            let mut other = material(dark);
            other.set_token(name, ODD);
            !same(&**plain, &*other)
        });
        assert!(drawn, "{name} changes nothing");
    }
}
