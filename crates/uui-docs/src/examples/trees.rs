// SPDX-License-Identifier: MPL-2.0

use uui_controls::Icon;
use uui_core::{NodeId, Ui, UiEvent};
use uui_lists::{Tree, TreeNode};

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    let work = TreeNode::new(2, "Work").icon(Icon::Folder).child(TreeNode::new(3, "Clients").icon(Icon::Folder)).child(TreeNode::new(4, "Reports").icon(Icon::Folder));
    let documents = TreeNode::new(1, "Documents").icon(Icon::Folder).expanded(true).child(work).child(TreeNode::new(5, "Personal").icon(Icon::Folder));
    let pictures = TreeNode::new(6, "Pictures").icon(Icon::Folder).child(TreeNode::new(7, "2026").icon(Icon::Folder));
    ui.add(at, Tree::new(vec![documents, pictures]).named("Folders").selected(1).visible_rows(8));

    |_, _| {}
}
