// SPDX-License-Identifier: MPL-2.0

use uui_controls::{Button, CheckBox, Icon, Label, Slider};
use uui_core::{ButtonKind, Flex, Flow, Justify, NodeId, TextRole, Ui, UiEvent};
use uui_inputs::{TextArea, TextField};
use uui_lists::{List, ListItem};

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    // This page gives the direction. An app says it once: ui.set_direction(Direction::Rtl).
    ui.add(at, Label::new("הגדרות").role(TextRole::Title).heading());
    ui.add(at, Label::new("הגרסה החדשה (Universal UI 2.5) פועלת גם ב-Windows 95 [וגם בדפדפן], ותופסת פחות מ-3 MB בזיכרון.").wrap());

    let row = ui.add(at, Flow { gap: 16 });
    ui.add(row, TextField::new("שם").text("נועה לוי").width(200));
    ui.add(row, TextField::new("טלפון").text("+972 3 555 0142").width(200));
    ui.add(row, TextField::new("תיקייה").text("C:\\Users\\Noa").width(200));

    let mail = [("נועה לוי", "09:12", "המספרים של מרץ (25%)"), ("Bruno Reis", "יום שני", "ארוחת צהריים ביום שישי?")];
    ui.add(at, List::new(mail.map(|(from, date, subject)| ListItem::new(from).strong().trailing(date).secondary(subject).icon(Icon::Inbox))).named("הודעות").selected(0));
    ui.add(at, TextArea::new("הערות").text("שלום! זו שורה בעברית.\nThis line is in English.").rows(3));

    let row = ui.add(at, Flow { gap: 16 });
    ui.add(row, CheckBox::new("לזכור אותי").checked(true));
    ui.add(row, Slider::new("עוצמה", 0, 100).value(60).width(180));
    let row = ui.add(at, Flex::row().gap(8).justify(Justify::End));
    ui.add(row, Button::new("אישור").kind(ButtonKind::Filled));
    ui.add(row, Button::new("ביטול"));

    |_, _| {}
}
