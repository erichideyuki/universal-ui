// SPDX-License-Identifier: MPL-2.0

use uui_controls::{Button, Icon, Label, Switch};
use uui_core::{ButtonKind, Flex, Flow, Justify, NodeId, TextRole, Ui, UiEvent};
use uui_inputs::{Select, TextArea, TextField};
use uui_lists::{Tree, TreeNode};
use uui_navigation::Tabs;

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    // This page gives the direction. An app says it once: ui.set_direction(Direction::Rtl).
    ui.add(at, Label::new("الإعدادات").role(TextRole::Title).heading());
    ui.add(at, Label::new("يعمل الإصدار الجديد (Universal UI 2.5) على Windows 95 وما بعده [وفي المتصفح أيضًا]، ويحتاج إلى أقل من ٣ ميغابايت.").wrap());

    let tabs = ui.add(at, Tabs::new(&["عام", "الملفات"]).named("الإعدادات"));
    let page = Tabs::add_panel(ui, tabs, Flex::column().pad(16).gap(14));
    let row = ui.add(page, Flow { gap: 16 });
    ui.add(row, TextField::new("الاسم").text("ليلى حداد").width(200));
    ui.add(row, TextField::new("الهاتف").text("+٢٠ ٢ ٥٥٥ ٠١٤٢").width(200));
    ui.add(row, Select::new("اللغة", ["العربية", "English"]).selected(0).width(160));
    ui.add(page, TextArea::new("ملاحظات").text("السَّلامُ عليكم! الخصم 25% حتى ٣١ مارس.\nThis line is in English.").rows(3));
    ui.add(page, Switch::new("الإشعارات").on(true));

    let page = Tabs::add_panel(ui, tabs, Flex::column().pad(16));
    let file = |id, name| TreeNode::new(id, name).icon(Icon::File);
    ui.add(page, Tree::new(vec![TreeNode::new(1, "المستندات").icon(Icon::Folder).child(file(2, "تقرير (1).txt")).child(file(3, "لا شيء"))]).visible_rows(4));

    let row = ui.add(at, Flex::row().gap(8).justify(Justify::End));
    ui.add(row, Button::new("موافق").kind(ButtonKind::Filled));
    ui.add(row, Button::new("إلغاء"));

    |_, _| {}
}
