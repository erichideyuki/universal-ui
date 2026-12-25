// SPDX-License-Identifier: MPL-2.0

//! What assistive technology needs from every screen, whatever is on it.

use uui_core::{AccessNode, NodeId, Rect, Role, UNBOUNDED, Ui, shape};

/// Asserts that a screen has nothing of [`access_problems`].
///
/// # Panics
/// With every problem found.
#[track_caller]
pub fn assert_accessible(ui: &mut Ui) {
    let problems = access_problems(ui);
    assert!(problems.is_empty(), "not accessible:\n  {}", problems.join("\n  "));
}

/// What a screen reader could not tell of the screen as it is now:
///
/// - a component Tab stops at, or an item, without a role or a name;
/// - two items of a component with the same index, or a depth that skips a level;
/// - a position outside its total, a number outside its range;
/// - selected or checked in a role that has neither (WAI-ARIA 1.2, "Used in
///   Roles" of `aria-selected` and `aria-checked`), items inside a button. A
///   link may be selected, which that table does not have: it is how a side bar
///   tells the chosen destination, an item of a list for Windows; the web page
///   leaves it out and uses [`uui_core::Access::current`];
/// - a current item that is not there, an error with no reason;
/// - a rectangle that is empty, out of the window, or out of its component;
/// - a text field without its text, a caret inside a character, lines with
///   holes, or a wrong count of edges or of cells;
/// - a label said again by the control after it.
pub fn access_problems(ui: &mut Ui) -> Vec<String> {
    let mut out = Vec::new();
    let nodes = ui.access();
    for id in ui.tab_order() {
        let r = ui.rect(id);
        if !nodes.iter().any(|n| n.id == id && n.item.is_none()) {
            out.push(format!("the component at {r:?} takes the focus and has no role"));
        }
    }
    let stops = ui.tab_order();
    for (at, n) in nodes.iter().enumerate() {
        let what = format!("{:?} {:?}{}", n.access.role, n.access.name, n.item.map_or(String::new(), |i| format!(" (item {i})")));
        let mut bad = |problem: String| out.push(format!("{what}: {problem}"));
        check_data(n, stops.contains(&n.id), &mut bad);
        check_place(ui, n, &mut bad);
        if n.item.is_none() {
            let items: Vec<&AccessNode> = nodes[at + 1..].iter().take_while(|i| i.id == n.id && i.item.is_some()).collect();
            check_items(n, &items, &mut bad);
            check_text(ui, n.id, n, &mut bad);
        }
        let label = |s: &str| s.trim().trim_end_matches([':', '*']).trim().to_lowercase();
        if n.access.role == Role::Text
            && let Some(next) = nodes.get(at + 1)
            && stops.contains(&next.id)
            && label(&next.access.name) == label(&n.access.name)
        {
            bad(format!("said again by the {:?} after it", next.access.role));
        }
    }
    out
}

fn check_data(n: &AccessNode, stop: bool, bad: &mut dyn FnMut(String)) {
    use Role as R;
    let a = &n.access;
    // a row is told by its cells, and a cell may be empty
    let may_be_nameless = matches!(a.role, R::Row | R::Separator | R::Cell | R::ColumnHeader | R::None);
    if a.name.trim().is_empty() && (stop || n.item.is_some()) && !may_be_nameless {
        bad("no name".into());
    }
    if n.item.is_some() && a.role == R::None {
        bad("an item without a role".into());
    }
    if let Some((at, of)) = a.position
        && !(1..=of).contains(&at)
    {
        bad(format!("position {at} of {of}"));
    }
    if let Some((v, min, max)) = a.range
        && !(min..=max).contains(&v)
    {
        bad(format!("{v} is not in {min}..={max}"));
    }
    if a.selected.is_some() && !matches!(a.role, R::ListItem | R::TreeItem | R::Tab | R::Row | R::Cell | R::ColumnHeader | R::Link) {
        bad("this role cannot be selected".into());
    }
    if a.checked.is_some() && !matches!(a.role, R::CheckBox | R::Radio | R::Switch | R::Button | R::MenuItem | R::ListItem | R::TreeItem) {
        bad("this role cannot be checked".into());
    }
    if a.role == R::Heading && a.level.is_some_and(|l| !(1..=6).contains(&l)) || a.level == Some(0) {
        bad(format!("level {:?}", a.level));
    }
    if a.invalid && a.description.is_empty() {
        bad("invalid, and does not say why".into());
    }
}

fn check_items(n: &AccessNode, items: &[&AccessNode], bad: &mut dyn FnMut(String)) {
    if !items.is_empty() && n.access.role == Role::Button {
        bad("a button is read as a single thing: it cannot have items".into());
    }
    let mut depth = n.depth;
    for (k, i) in items.iter().enumerate() {
        if items[..k].iter().any(|o| o.item == i.item) {
            bad(format!("two items with the index {:?}", i.item));
        }
        if i.depth > depth + 1 {
            bad(format!("item {:?} skips a level", i.item));
        }
        depth = i.depth;
    }
    // of a virtualized component the current item may be out of view
    let whole = items.iter().all(|i| i.access.position.is_none());
    if let Some(active) = n.access.active_item
        && whole
        && !items.iter().any(|i| i.item == Some(active))
    {
        bad(format!("the current item, {active}, is not there"));
    }
}

fn check_place(ui: &Ui, n: &AccessNode, bad: &mut dyn FnMut(String)) {
    let window: Rect = ui.visible_part(ui.root(), [-UNBOUNDED, -UNBOUNDED, UNBOUNDED, UNBOUNDED]);
    let r = n.rect;
    if shape::is_empty(r) {
        bad(format!("empty rectangle {r:?}"));
        return;
    }
    // under something that scrolls it may be anywhere
    let scrolled = ui.clip_of(n.id).is_some();
    if n.item.is_none() {
        if !scrolled && shape::intersect(r, window) != r {
            bad(format!("{r:?} is not in the window {window:?}"));
        }
    } else if shape::is_empty(shape::intersect(r, ui.rect(n.id))) {
        bad(format!("{r:?} is not in its component {:?}", ui.rect(n.id)));
    }
}

fn check_text(ui: &mut Ui, id: NodeId, n: &AccessNode, bad: &mut dyn FnMut(String)) {
    let Some(text) = ui.access_text(id) else {
        if matches!(n.access.role, Role::TextField | Role::SearchField) {
            bad("no text to follow the caret in".into());
        }
        return;
    };
    let Some(value) = &n.access.value else {
        bad("a text and no value".into());
        return;
    };
    for (what, at) in [("caret", text.caret), ("anchor", text.anchor)] {
        if !value.is_char_boundary(at) {
            bad(format!("the {what}, {at}, is not at a character of {value:?}"));
        }
    }
    let mut at = 0;
    for (i, l) in text.lines.iter().enumerate() {
        let Some(line) = value.get(l.start..l.end).filter(|_| l.start == at) else {
            bad(format!("line {i} is {}..{} and should start at {at} of {value:?}", l.start, l.end));
            return;
        };
        if l.edges.len() != line.chars().count() + 1 {
            bad(format!("line {i}, {line:?}, has {} edges", l.edges.len()));
        }
        if l.cells.is_empty() {
            if l.rtl || l.edges.windows(2).any(|w| w[0] > w[1]) {
                bad(format!("the edges of line {i} go back: {:?}", l.edges));
            }
        } else if l.cells.len() != line.chars().count() || l.cells.iter().any(|c| c[0] > c[1]) {
            bad(format!("line {i}, {line:?}, has the cells {:?}", l.cells));
        }
        at = l.end;
    }
    if text.lines.is_empty() || at != value.len() {
        bad(format!("the lines end at {at} of {value:?}"));
    }
}
