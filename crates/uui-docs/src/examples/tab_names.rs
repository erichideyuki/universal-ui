// SPDX-License-Identifier: MPL-2.0

use uui_controls::Label;
use uui_core::{Action, Flex, NodeId, Ui, UiEvent};
use uui_inputs::TextField;
use uui_navigation::{TabField, Tabs};
use uui_overlays::{MenuEntry, MenuPopup};

const RENAME: u32 = 1;

/// The name of a tab that is being written.
struct Renaming {
    tab: usize,
    over: TabField,
    text: String,
}

fn rename(ui: &mut Ui, tabs: NodeId, tab: usize) -> Option<Renaming> {
    let text = ui.get::<Tabs>(tabs)?.tabs()[tab].label.clone();
    let mut field = TextField::new("").named("Name of the sheet").text(&text);
    field.select(0, text.len());
    let over = Tabs::open_field(ui, tabs, tab, field)?;
    Some(Renaming { tab, over, text })
}

/// Why a name cannot be used.
fn refused(ui: &Ui, tabs: NodeId, r: &Renaming) -> Option<&'static str> {
    let (name, all) = (r.text.trim().to_lowercase(), ui.get::<Tabs>(tabs)?.tabs());
    if name.is_empty() {
        return Some("Write a name.");
    }
    all.iter().enumerate().any(|(i, t)| i != r.tab && t.label.to_lowercase() == name).then_some("Already in use.")
}

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    let tabs = ui.add(at, Tabs::new(&["Budget", "Travel", "People"]).named("Sheets").editable());
    for text in ["What the year costs.", "Who goes where, and when.", "Names and telephones."] {
        let panel = Tabs::add_panel(ui, tabs, Flex::column().pad(16));
        ui.add(panel, Label::new(text));
    }
    let mut renaming: Option<Renaming> = None;

    move |ui, event| match event.action {
        Action::DoubleClick(tab) => renaming = rename(ui, tabs, tab),
        Action::Menu { x, y, .. } => {
            let menu = MenuPopup::new(vec![MenuEntry::new(RENAME, "Rename")]).named("Sheet");
            ui.open_layer(Box::new(menu), MenuPopup::layer_at(x, y), None);
        }
        // the menu chose the tab
        Action::Command(RENAME) => renaming = rename(ui, tabs, ui.get::<Tabs>(tabs).unwrap().current()),
        Action::Edit => {
            if let Some(r) = renaming.as_mut().filter(|r| r.over.field == event.source)
                && let Some(field) = ui.get_mut::<TextField>(r.over.field)
            {
                r.text = field.value().into();
                field.set_error(None);
            }
        }
        // Enter, or a press elsewhere, which closed the field
        Action::Click | Action::Dismiss => {
            let Some(r) = renaming.take_if(|r| r.over.layer == event.source) else { return };
            match refused(ui, tabs, &r) {
                None => {
                    Tabs::set_label(ui, tabs, r.tab, r.text.trim());
                    ui.close_layer(r.over.layer);
                }
                Some(why) => {
                    if let Some(field) = ui.get_mut::<TextField>(r.over.field) {
                        field.set_error(Some(why));
                        renaming = Some(r);
                    }
                }
            }
        }
        _ => {}
    }
}
