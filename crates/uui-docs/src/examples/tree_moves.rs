// SPDX-License-Identifier: MPL-2.0

use uui_controls::Label;
use uui_core::{Action, ColorRole, NodeId, Ui, UiEvent};
use uui_lists::{Tree, TreeNode};

const SUMMARY: u32 = 1;

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    // The headings of a document, by the number that the app gave to each.
    let results = TreeNode::new(4, "Results").expanded(true).child(TreeNode::new(5, "Interviews")).child(TreeNode::new(6, "Measures"));
    let method = TreeNode::new(2, "Method").child(TreeNode::new(3, "Who took part")).child(TreeNode::new(8, "Questions asked"));
    let headings = vec![TreeNode::new(SUMMARY, "Summary"), method, results, TreeNode::new(7, "Next steps")];
    // The summary stays first, with nothing in it.
    let may = |to: &uui_lists::MovedNode| to.id != SUMMARY && to.parent != Some(SUMMARY) && (to.parent.is_some() || to.at > 0);
    let tree = ui.add(at, Tree::new(headings).named("Headings").selected(4).visible_rows(9).movable_if(may));
    let told = ui.add(at, Label::new("Drag a heading, or use Alt with the arrows.").color(ColorRole::TextDim));

    move |ui, event| {
        if event.source == tree && event.action == Action::Moved {
            let tree = ui.get_mut::<Tree>(tree).unwrap();
            let Some(moved) = tree.moved() else { return };
            let mut name = |id: u32| tree.node_mut(id).map_or(String::new(), |n| n.label.clone());
            let inside = moved.parent.map_or("At the top".into(), |p| format!("In {}", name(p)));
            let text = format!("{inside}, {} has the place {}.", name(moved.id), moved.at + 1);
            ui.get_mut::<Label>(told).unwrap().set_text(&text);
        }
    }
}
