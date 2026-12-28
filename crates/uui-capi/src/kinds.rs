// SPDX-License-Identifier: MPL-2.0

//! The components by number. A new one is a [`Kind`] and a line in [`KINDS`]:
//! how to build it from its properties and which of them the user changes.

use std::sync::Mutex;

use uui_controls::{Avatar, Badge, Button, ButtonGroup, CheckBox, Divider, Fab, GroupButton, Icon, IconButton, Label, LoadingIndicator, Progress, RadioGroup, Slider, Switch};
use uui_core::{Align, ButtonKind, ButtonSize, CardKind, Checked, ColorRole, Event, Extent, FabKind, FabSize, FieldKind, Flex, IconButtonKind, IconButtonWidth, Measure, NodeId, TextRole, Ui, Widget};
use uui_inputs::{Chip, ChipField, ChipSet, ComboBox, NumberField, SearchField, SegmentedButton, Select, TextArea, TextField};
use uui_lists::{List, RowMark, SelectionMode, Table, Tree};
use uui_navigation::{Breadcrumb, MenuBar, NavigationBar, SideBar, StatusBar, Tabs, TaskPane, ToolBar};
use uui_overlays::{FabMenu, MenuButton, MenuEntry, MenuPopup, SplitButton};
use uui_pickers::{Calendar, CalendarNames, Date, DateField, DateFormat, DateOrder};
use uui_surfaces::{Card, Expander, GroupBox};

use crate::items;
use crate::props::*;

/// "No date" as a number.
pub const NO_DATE: i32 = i32::MIN;

/// A component of the interface.
trait Kind {
    type W: Widget;

    /// Its items are one inside the other, by level.
    const LEVELS: bool = false;

    fn build(p: &Props) -> Self::W;

    /// Puts in the bag what the user may have changed.
    fn read(w: &Self::W, p: &mut Props) {
        let _ = (w, p);
    }

    /// Changes one property in place, for those the app changes while it runs;
    /// false builds the component again, which forgets the caret and the scroll.
    fn put(w: &mut Self::W, prop: u32, p: &Props) -> bool {
        let _ = (w, prop, p);
        false
    }
}

/// What the interface does with a kind.
pub struct Entry {
    pub id: u32,
    pub name: &'static str,
    pub levels: bool,
    pub add: fn(&mut Ui, NodeId, &Props) -> NodeId,
    pub read: fn(&Ui, NodeId, &mut Props),
    pub put: fn(&mut Ui, NodeId, u32, &Props),
}

const fn entry<K: Kind>(id: u32, name: &'static str) -> Entry {
    Entry { id, name, levels: K::LEVELS, add: |ui, at, p| ui.add(at, K::build(p)), read: read::<K>, put: put::<K> }
}

fn read<K: Kind>(ui: &Ui, node: NodeId, p: &mut Props) {
    if let Some(w) = ui.get::<K::W>(node) {
        K::read(w, p);
    }
}

fn put<K: Kind>(ui: &mut Ui, node: NodeId, prop: u32, p: &Props) {
    if ui.get_mut::<K::W>(node).is_none_or(|w| K::put(w, prop, p)) {
        return;
    }
    if ui.owned_layer(node).is_some() {
        // what is open was made by the component that goes away
        ui.dismiss_light();
    }
    if let Some(w) = ui.get_mut::<K::W>(node) {
        *w = K::build(p);
    }
    if ui.focus() == Some(node) {
        ui.send(node, Event::Focus(true));
    }
}

macro_rules! kinds {
    ($($name:ident = $id:literal,)*) => {
        /// Every kind.
        pub const KINDS: &[Entry] = &[$(entry::<$name>($id, stringify!($name))),*];
    };
}

kinds! {
    ButtonK = 1,
    IconButtonK = 2,
    FabK = 3,
    CheckBoxK = 4,
    RadioGroupK = 5,
    SwitchK = 6,
    SliderK = 7,
    ProgressK = 8,
    LabelK = 9,
    BadgeK = 10,
    DividerK = 11,
    AvatarK = 12,
    TextFieldK = 13,
    SearchFieldK = 14,
    TextAreaK = 15,
    NumberFieldK = 16,
    SelectK = 17,
    ComboBoxK = 18,
    ChipK = 19,
    ChipFieldK = 20,
    SegmentedK = 21,
    ListK = 22,
    TableK = 23,
    TreeK = 24,
    TabsK = 25,
    BreadcrumbK = 26,
    DateFieldK = 27,
    CalendarK = 28,
    MenuButtonK = 29,
    MenuBarK = 30,
    ToolBarK = 31,
    StatusBarK = 32,
    SideBarK = 33,
    NavigationBarK = 34,
    TaskPaneK = 35,
    CardK = 36,
    GroupBoxK = 37,
    ExpanderK = 38,
    ColumnK = 39,
    RowK = 40,
    SlotK = 41,
    LoadingIndicatorK = 42,
    ButtonGroupK = 43,
    SplitButtonK = 44,
    FabMenuK = 45,
    ChipSetK = 46,
}

/// `$w = $w.f(..)` for each property that was given.
macro_rules! with {
    ($w:ident, $p:ident, $($prop:ident => $f:ident),*) => {
        $(if let Some(v) = $p.int($prop) { $w = $w.$f(v); })*
    };
}

/// `$w = $w.f()` for each property that is on.
macro_rules! when {
    ($w:ident, $p:ident, $($prop:ident => $f:ident),*) => {
        $(if $p.on($prop) { $w = $w.$f(); })*
    };
}

/// One of a list by its number; the first one for a number out of it.
fn pick<T: Copy>(all: &[T], p: &Props, prop: u32) -> Option<T> {
    p.int(prop).map(|v| usize::try_from(v).ok().and_then(|v| all.get(v)).copied().unwrap_or(all[0]))
}

fn icon(p: &Props) -> Option<Icon> {
    items::icon(p.int(ICON).unwrap_or(0))
}

const BUTTONS: [ButtonKind; 6] =
    [ButtonKind::Standard, ButtonKind::Filled, ButtonKind::Tonal, ButtonKind::Text, ButtonKind::Elevated, ButtonKind::Outlined];

/// The size a button was given.
fn button_size(p: &Props) -> Option<ButtonSize> {
    usize::try_from(p.int(BUTTON_SIZE)?).ok()?.checked_sub(1).and_then(|i| ButtonSize::ALL.get(i)).copied()
}

struct ButtonK;
impl Kind for ButtonK {
    type W = Button;
    fn build(p: &Props) -> Button {
        let mut w = Button::new(p.text(TEXT)).kind(pick(&BUTTONS, p, VARIANT).unwrap_or_default());
        w.set_default(p.on(DEFAULT));
        if let Some(size) = button_size(p) {
            w = w.size(size);
        }
        when!(w, p, SQUARE => square);
        if p.on(TOGGLE) {
            w = w.toggle(p.on(CHECKED));
        }
        match icon(p) {
            Some(i) => w.icon(i),
            None => w,
        }
    }
    fn read(w: &Button, p: &mut Props) {
        if p.on(TOGGLE) {
            p.set_int(CHECKED, w.is_on().into());
        }
    }
    fn put(w: &mut Button, prop: u32, p: &Props) -> bool {
        match prop {
            TEXT => w.set_text(p.text(TEXT)),
            DEFAULT => w.set_default(p.on(DEFAULT)),
            CHECKED => w.set_on(p.on(CHECKED)),
            _ => return false,
        }
        true
    }
}

const ICON_BUTTONS: [IconButtonKind; 4] = [IconButtonKind::Standard, IconButtonKind::Filled, IconButtonKind::Tonal, IconButtonKind::Outlined];

struct IconButtonK;
impl Kind for IconButtonK {
    type W = IconButton;
    fn build(p: &Props) -> IconButton {
        let mut w = IconButton::new(icon(p).unwrap_or(Icon::More), p.text(TEXT)).kind(pick(&ICON_BUTTONS, p, VARIANT).unwrap_or_default());
        if let Some(size) = button_size(p) {
            w = w.size(size);
        }
        when!(w, p, SQUARE => square);
        w = w.width(pick(&[IconButtonWidth::Default, IconButtonWidth::Narrow, IconButtonWidth::Wide], p, BUTTON_WIDTH).unwrap_or_default());
        if p.on(TOGGLE) { w.toggle(p.on(CHECKED)) } else { w }
    }
    fn read(w: &IconButton, p: &mut Props) {
        p.set_int(CHECKED, w.is_on().into());
    }
    fn put(w: &mut IconButton, prop: u32, p: &Props) -> bool {
        match prop {
            CHECKED if p.on(TOGGLE) => w.set_on(p.on(CHECKED)),
            _ => return false,
        }
        true
    }
}

fn fab_look(p: &Props) -> (FabKind, FabSize) {
    use FabKind::{Primary, PrimaryContainer, Secondary, SecondaryContainer, Tertiary, TertiaryContainer};
    let kinds = [PrimaryContainer, SecondaryContainer, TertiaryContainer, Primary, Secondary, Tertiary];
    (pick(&kinds, p, FAB_COLOR).unwrap_or_default(), pick(&[FabSize::Regular, FabSize::Medium, FabSize::Large], p, FAB_SIZE).unwrap_or_default())
}

struct FabMenuK;
impl Kind for FabMenuK {
    type W = FabMenu;
    fn build(p: &Props) -> FabMenu {
        let (kind, size) = fab_look(p);
        FabMenu::new(icon(p).unwrap_or(Icon::Plus), p.text(TEXT), items::menu(p.text(ITEMS))).kind(kind).size(size)
    }
    fn read(w: &FabMenu, p: &mut Props) {
        p.set_int(OPEN, w.is_open().into());
    }
}

struct SplitButtonK;
impl Kind for SplitButtonK {
    type W = SplitButton;
    const LEVELS: bool = true;
    fn build(p: &Props) -> SplitButton {
        let mut w = SplitButton::new(p.text(TEXT), p.text(NAME), items::menu(p.text(ITEMS))).kind(pick(&BUTTONS, p, VARIANT).unwrap_or_default());
        if let Some(size) = button_size(p) {
            w = w.size(size);
        }
        match icon(p) {
            Some(i) => w.icon(i),
            None => w,
        }
    }
    fn read(w: &SplitButton, p: &mut Props) {
        p.set_int(OPEN, w.is_open().into());
    }
}

struct ButtonGroupK;
impl Kind for ButtonGroupK {
    type W = ButtonGroup;
    fn build(p: &Props) -> ButtonGroup {
        let on = items::numbers(p.text(SELECTION));
        let given = items::items(p.text(ITEMS));
        let all = given.iter().enumerate().map(|(n, i)| {
            let b = match i.icon {
                Some(icon) if !i.has(items::SHOW_TEXT) => GroupButton::only_icon(icon, i.text),
                Some(icon) => GroupButton::new(i.text).icon(icon),
                None => GroupButton::new(i.text),
            };
            let b = b.enabled(!i.has(items::DISABLED));
            if i.has(items::CHECKABLE | items::CHECKED) { b.toggle(on.contains(&n)) } else { b }
        });
        let mut w = ButtonGroup::new(p.text(NAME), all.collect()).kind(pick(&BUTTONS, p, VARIANT).unwrap_or(ButtonKind::Tonal));
        if let Some(size) = button_size(p) {
            w = w.size(size);
        }
        when!(w, p, SQUARE => square);
        if p.on(MULTIPLE) { w } else { w.single() }
    }
    fn read(w: &ButtonGroup, p: &mut Props) {
        let n = items::items(p.text(ITEMS)).len();
        p.set_text(SELECTION, &items::write_numbers((0..n).filter(|i| w.is_on(*i))));
    }
    fn put(w: &mut ButtonGroup, prop: u32, p: &Props) -> bool {
        if prop == SELECTION {
            let on = items::numbers(p.text(SELECTION));
            for i in 0..items::items(p.text(ITEMS)).len() {
                w.set_on(i, false);
                if on.contains(&i) {
                    w.set_on(i, true);
                }
            }
        }
        prop == SELECTION
    }
}

struct FabK;
impl Kind for FabK {
    type W = Fab;
    fn build(p: &Props) -> Fab {
        let (kind, size) = fab_look(p);
        let mut w = Fab::new(icon(p).unwrap_or(Icon::Plus), p.text(TEXT)).kind(kind).size(size);
        w.set_extended(p.on(WRAP));
        w
    }
}

fn checked(p: &Props) -> Checked {
    match p.int(CHECKED) {
        Some(1) => Checked::On,
        Some(2) => Checked::Mixed,
        _ => Checked::Off,
    }
}

struct CheckBoxK;
impl Kind for CheckBoxK {
    type W = CheckBox;
    fn build(p: &Props) -> CheckBox {
        let mut w = CheckBox::new(p.text(TEXT)).name(p.text(NAME));
        w.set_state(checked(p));
        w
    }
    fn read(w: &CheckBox, p: &mut Props) {
        p.set_int(CHECKED, match w.state() {
            Checked::Off => 0,
            Checked::On => 1,
            Checked::Mixed => 2,
        });
    }
    fn put(w: &mut CheckBox, prop: u32, p: &Props) -> bool {
        if prop == CHECKED {
            w.set_state(checked(p));
        }
        prop == CHECKED
    }
}

struct RadioGroupK;
impl Kind for RadioGroupK {
    type W = RadioGroup;
    fn build(p: &Props) -> RadioGroup {
        let mut w = RadioGroup::new(p.text(NAME), &items::labels(p.text(ITEMS)));
        when!(w, p, HORIZONTAL => horizontal);
        w.set_selected(p.index(SELECTED));
        w
    }
    fn read(w: &RadioGroup, p: &mut Props) {
        p.set_index(SELECTED, w.chosen());
    }
    fn put(w: &mut RadioGroup, prop: u32, p: &Props) -> bool {
        if prop == SELECTED {
            w.set_selected(p.index(SELECTED));
        }
        prop == SELECTED
    }
}

struct SwitchK;
impl Kind for SwitchK {
    type W = Switch;
    fn build(p: &Props) -> Switch {
        Switch::new(p.text(TEXT)).name(p.text(NAME)).on(p.on(CHECKED))
    }
    fn read(w: &Switch, p: &mut Props) {
        p.set_int(CHECKED, w.is_on().into());
    }
    fn put(w: &mut Switch, prop: u32, p: &Props) -> bool {
        if prop == CHECKED {
            w.set_on(p.on(CHECKED));
        }
        prop == CHECKED
    }
}

/// Limits in order; a range of nothing is a point.
fn limits(p: &Props) -> (i32, i32) {
    let min = p.int(MIN).unwrap_or(0);
    (min, p.int(MAX).unwrap_or(100).max(min))
}

struct SliderK;
impl Kind for SliderK {
    type W = Slider;
    fn build(p: &Props) -> Slider {
        let (min, max) = limits(p);
        let mut w = Slider::new(p.text(NAME), min, max).step(p.int(STEP).unwrap_or(1).max(1));
        with!(w, p, PAGE => page, WIDTH => width);
        w.value(p.int(VALUE).unwrap_or(min))
    }
    fn read(w: &Slider, p: &mut Props) {
        p.set_int(VALUE, w.current());
    }
    fn put(w: &mut Slider, prop: u32, p: &Props) -> bool {
        if prop == VALUE {
            w.set_value(p.int(VALUE).unwrap_or(0));
        }
        prop == VALUE
    }
}

fn done(p: &Props) -> Option<u16> {
    (!p.on(BUSY)).then(|| p.int(VALUE).unwrap_or(0).clamp(0, 1000) as u16)
}

struct ProgressK;
impl Kind for ProgressK {
    type W = Progress;
    fn build(p: &Props) -> Progress {
        let mut w = if p.int(VARIANT) == Some(1) { Progress::ring(p.text(NAME)) } else { Progress::bar(p.text(NAME)) };
        with!(w, p, WIDTH => length);
        w.set_value(done(p));
        w
    }
    fn put(w: &mut Progress, prop: u32, p: &Props) -> bool {
        if matches!(prop, VALUE | BUSY) {
            w.set_value(done(p));
        }
        matches!(prop, VALUE | BUSY)
    }
}

struct LoadingIndicatorK;
impl LoadingIndicatorK {
    /// Busy until it has a value.
    fn done(p: &Props) -> Option<u16> {
        p.int(VALUE).and_then(|_| done(p))
    }
}
impl Kind for LoadingIndicatorK {
    type W = LoadingIndicator;
    fn build(p: &Props) -> LoadingIndicator {
        let mut w = LoadingIndicator::new(p.text(NAME));
        with!(w, p, WIDTH => size);
        if p.int(VARIANT) == Some(1) {
            w = w.contained();
        }
        w.set_value(LoadingIndicatorK::done(p));
        w
    }
    fn put(w: &mut LoadingIndicator, prop: u32, p: &Props) -> bool {
        if matches!(prop, VALUE | BUSY) {
            w.set_value(LoadingIndicatorK::done(p));
        }
        matches!(prop, VALUE | BUSY)
    }
}

struct LabelK;
impl Kind for LabelK {
    type W = Label;
    fn build(p: &Props) -> Label {
        let mut w = Label::new(p.text(TEXT));
        if let Some(level) = p.int(HEADING).filter(|v| *v > 0) {
            w = w.heading_level(level.cast_unsigned());
        }
        if let Some(role) = pick(TextRole::ALL, p, TEXT_ROLE) {
            w = w.role(role);
        }
        if let Some(color) = pick(ColorRole::ALL, p, COLOR_ROLE) {
            w = w.color(color);
        }
        if let Some(align) = pick(&[Align::Start, Align::Centre, Align::End], p, ALIGN) {
            w = w.align(align);
        }
        when!(w, p, WRAP => wrap);
        w
    }
    fn put(w: &mut Label, prop: u32, p: &Props) -> bool {
        if prop == TEXT {
            w.set_text(p.text(TEXT));
        }
        prop == TEXT
    }
}

struct BadgeK;
impl Kind for BadgeK {
    type W = Badge;
    fn build(p: &Props) -> Badge {
        match p.text(TEXT) {
            "" => Badge::dot(p.text(NAME)),
            text => Badge::new(text).name(p.text(NAME)),
        }
    }
}

struct DividerK;
impl Kind for DividerK {
    type W = Divider;
    fn build(p: &Props) -> Divider {
        if p.int(HORIZONTAL).unwrap_or(1) != 0 { Divider::new() } else { Divider::vertical() }
    }
}

struct AvatarK;
impl Kind for AvatarK {
    type W = Avatar;
    fn build(p: &Props) -> Avatar {
        let mut w = Avatar::new(p.text(TEXT));
        with!(w, p, WIDTH => side);
        w
    }
}

const FIELDS: [FieldKind; 3] = [FieldKind::Outlined, FieldKind::Filled, FieldKind::Search];

fn error(p: &Props) -> Option<&str> {
    Some(p.text(ERROR)).filter(|e| !e.is_empty())
}

/// Positions of the interface count UTF-16 units, those of the components
/// bytes.
pub fn units(text: &str, bytes: usize) -> usize {
    text.get(..bytes).unwrap_or(text).encode_utf16().count()
}

pub fn bytes(text: &str, units: usize) -> usize {
    let mut left = units;
    text.char_indices()
        .find(|(_, c)| {
            let out = left < c.len_utf16();
            left = left.saturating_sub(c.len_utf16());
            out
        })
        .map_or(text.len(), |(i, _)| i)
}

/// The selection given to a text, in bytes.
fn range(text: &str, p: &Props) -> Option<(usize, usize)> {
    let [from, to] = items::numbers(p.text(SELECTION))[..] else { return None };
    Some((bytes(text, from), bytes(text, to)))
}

struct TextFieldK;
impl Kind for TextFieldK {
    type W = TextField;
    fn build(p: &Props) -> TextField {
        let mut w = TextField::new(p.text(LABEL)).placeholder(p.text(PLACEHOLDER)).helper(p.text(HELPER)).kind(pick(&FIELDS, p, VARIANT).unwrap_or_default()).named(p.text(NAME));
        with!(w, p, WIDTH => width);
        when!(w, p, PASSWORD => password, READ_ONLY => read_only, REQUIRED => required);
        if let Some(most) = p.index(MAX_LENGTH).filter(|m| *m > 0) {
            w = w.max_length(most);
        }
        if let Some(icon) = icon(p) {
            w = w.leading(icon);
        }
        w = w.text(p.text(TEXT));
        w.set_error(error(p));
        w
    }
    fn read(w: &TextField, p: &mut Props) {
        p.set_text(TEXT, w.value());
        let (from, to) = w.selection();
        p.set_text(SELECTION, &items::write_numbers([units(w.value(), from), units(w.value(), to)]));
    }
    fn put(w: &mut TextField, prop: u32, p: &Props) -> bool {
        match prop {
            TEXT => w.set_text(p.text(TEXT)),
            ERROR => w.set_error(error(p)),
            HELPER => w.set_helper(p.text(HELPER)),
            READ_ONLY => w.set_read_only(p.on(READ_ONLY)),
            PASSWORD => w.set_password(p.on(PASSWORD)),
            MAX_LENGTH => w.set_max_length(p.index(MAX_LENGTH).filter(|m| *m > 0)),
            SELECTION => {
                if let Some((from, to)) = range(w.value(), p) {
                    w.select(from, to);
                }
            }
            _ => return false,
        }
        true
    }
}

struct SearchFieldK;
impl Kind for SearchFieldK {
    type W = SearchField;
    fn build(p: &Props) -> SearchField {
        let mut w = SearchField::new(p.text(PLACEHOLDER));
        with!(w, p, WIDTH => width);
        w.text(p.text(TEXT))
    }
    fn read(w: &SearchField, p: &mut Props) {
        p.set_text(TEXT, w.value());
    }
    fn put(w: &mut SearchField, prop: u32, p: &Props) -> bool {
        if prop == TEXT {
            w.set_text(p.text(TEXT));
        }
        prop == TEXT
    }
}

struct TextAreaK;
impl Kind for TextAreaK {
    type W = TextArea;
    fn build(p: &Props) -> TextArea {
        let mut w = TextArea::new(p.text(LABEL)).placeholder(p.text(PLACEHOLDER)).helper(p.text(HELPER)).kind(pick(&FIELDS, p, VARIANT).unwrap_or_default()).named(p.text(NAME));
        with!(w, p, ROWS => rows, WIDTH => width);
        when!(w, p, READ_ONLY => read_only, REQUIRED => required);
        if let Some(most) = p.index(MAX_LENGTH).filter(|m| *m > 0) {
            w = w.max_length(most);
        }
        w = w.text(p.text(TEXT));
        w.set_error(error(p));
        w
    }
    fn read(w: &TextArea, p: &mut Props) {
        p.set_text(TEXT, w.value());
        let (from, to) = w.selection();
        p.set_text(SELECTION, &items::write_numbers([units(w.value(), from), units(w.value(), to)]));
    }
    fn put(w: &mut TextArea, prop: u32, p: &Props) -> bool {
        match prop {
            TEXT => w.set_text(p.text(TEXT)),
            ERROR => w.set_error(error(p)),
            SELECTION => {
                if let Some((from, to)) = range(w.value(), p) {
                    w.select(from, to);
                }
            }
            _ => return false,
        }
        true
    }
}

struct NumberFieldK;
impl Kind for NumberFieldK {
    type W = NumberField;
    fn build(p: &Props) -> NumberField {
        let (min, max) = limits(p);
        let mut w = NumberField::new(p.text(LABEL), min, max).step(p.int(STEP).unwrap_or(1).max(1)).helper(p.text(HELPER)).named(p.text(NAME));
        with!(w, p, PAGE => page, WIDTH => width);
        when!(w, p, REQUIRED => required);
        w.value(p.int(VALUE).unwrap_or(min))
    }
    fn read(w: &NumberField, p: &mut Props) {
        p.set_int(VALUE, w.current());
    }
    fn put(w: &mut NumberField, prop: u32, p: &Props) -> bool {
        if prop == VALUE {
            w.set_value(p.int(VALUE).unwrap_or(0));
        }
        prop == VALUE
    }
}

struct SelectK;
impl Kind for SelectK {
    type W = Select;
    fn build(p: &Props) -> Select {
        let mut w = Select::new(p.text(LABEL), items::rows(p.text(ITEMS))).placeholder(p.text(PLACEHOLDER)).helper(p.text(HELPER)).kind(pick(&FIELDS, p, VARIANT).unwrap_or_default()).named(p.text(NAME));
        with!(w, p, WIDTH => width);
        when!(w, p, REQUIRED => required);
        w.set_selected(p.index(SELECTED));
        w.set_error(error(p));
        w
    }
    fn read(w: &Select, p: &mut Props) {
        p.set_index(SELECTED, w.chosen());
        p.set_int(OPEN, w.is_open().into());
    }
    fn put(w: &mut Select, prop: u32, p: &Props) -> bool {
        match prop {
            SELECTED => w.set_selected(p.index(SELECTED)),
            ERROR => w.set_error(error(p)),
            // opening is an input, which the tree does
            OPEN => {}
            _ => return false,
        }
        true
    }
}

struct ComboBoxK;
impl Kind for ComboBoxK {
    type W = ComboBox;
    fn build(p: &Props) -> ComboBox {
        let mut w = ComboBox::new(p.text(LABEL), items::rows(p.text(ITEMS))).placeholder(p.text(PLACEHOLDER)).named(p.text(NAME));
        with!(w, p, WIDTH => width);
        when!(w, p, REQUIRED => required, RESTRICTED => restricted);
        match p.index(SELECTED) {
            Some(i) => w.set_selected(Some(i)),
            None => w.set_text(p.text(TEXT)),
        }
        w
    }
    fn read(w: &ComboBox, p: &mut Props) {
        p.set_text(TEXT, w.value());
        p.set_index(SELECTED, w.chosen());
        p.set_int(OPEN, w.is_open().into());
    }
    fn put(w: &mut ComboBox, prop: u32, p: &Props) -> bool {
        match prop {
            SELECTED => w.set_selected(p.index(SELECTED)),
            TEXT => w.set_text(p.text(TEXT)),
            OPEN => {}
            _ => return false,
        }
        true
    }
}

struct ChipK;
impl Kind for ChipK {
    type W = Chip;
    fn build(p: &Props) -> Chip {
        let mut w = Chip::new(p.text(TEXT));
        if p.on(TOGGLE) {
            w = w.filter(p.on(CHECKED));
        }
        when!(w, p, REMOVABLE => removable, ELEVATED => elevated, PERSON => person);
        w = w.menu(p.text(NAME), items::menu(p.text(ITEMS)));
        match icon(p) {
            Some(i) => w.icon(i),
            None => w,
        }
    }
    fn read(w: &Chip, p: &mut Props) {
        p.set_int(CHECKED, w.is_checked().into());
    }
    fn put(w: &mut Chip, prop: u32, p: &Props) -> bool {
        if prop == CHECKED {
            w.set_checked(p.on(CHECKED));
        }
        prop == CHECKED
    }
}

struct ChipSetK;
impl Kind for ChipSetK {
    type W = ChipSet;
    fn build(p: &Props) -> ChipSet {
        let mut w = ChipSet::new(p.text(NAME), &items::labels(p.text(ITEMS)));
        when!(w, p, MULTIPLE => multiple, REQUIRED => required, ELEVATED => elevated);
        w.set_selected(&items::numbers(p.text(SELECTION)));
        w
    }
    fn read(w: &ChipSet, p: &mut Props) {
        let n = items::items(p.text(ITEMS)).len();
        p.set_text(SELECTION, &items::write_numbers((0..n).filter(|i| w.is_selected(*i))));
        p.set_index(SELECTED, w.chosen());
    }
    fn put(w: &mut ChipSet, prop: u32, p: &Props) -> bool {
        match prop {
            SELECTION => w.set_selected(&items::numbers(p.text(SELECTION))),
            SELECTED => w.set_selected(p.index(SELECTED).as_slice()),
            _ => return false,
        }
        true
    }
}

struct ChipFieldK;
impl Kind for ChipFieldK {
    type W = ChipField;
    fn build(p: &Props) -> ChipField {
        let mut w = ChipField::new(p.text(LABEL)).helper(p.text(HELPER)).named(p.text(NAME));
        with!(w, p, WIDTH => width);
        when!(w, p, REQUIRED => required);
        w.chips(items::labels(p.text(ITEMS)))
    }
    fn read(w: &ChipField, p: &mut Props) {
        p.set_text(ITEMS, &w.values().join("\u{1E}"));
        p.set_text(TEXT, w.typed());
    }
    fn put(w: &mut ChipField, prop: u32, p: &Props) -> bool {
        if prop == ITEMS {
            w.set_chips(items::labels(p.text(ITEMS)));
        }
        prop == ITEMS
    }
}

struct SegmentedK;
impl Kind for SegmentedK {
    type W = SegmentedButton;
    fn build(p: &Props) -> SegmentedButton {
        let all = items::items(p.text(ITEMS));
        let mut w = SegmentedButton::new(p.text(NAME), &all.iter().map(|i| i.text).collect::<Vec<_>>());
        if !all.is_empty()
            && let Some(icons) = all.iter().map(|i| i.icon).collect::<Option<Vec<_>>>()
        {
            w = w.icons(&icons);
        }
        when!(w, p, MULTIPLE => multiple, SQUARE => square);
        if let Some(size) = button_size(p) {
            w = w.size(size);
        }
        if let Some(kind) = p.int(VARIANT).and_then(|v| usize::try_from(v - 1).ok()).and_then(|v| BUTTONS.get(v)) {
            w = w.kind(*kind);
        }
        w.set_selected(&items::numbers(p.text(SELECTION)));
        w
    }
    fn read(w: &SegmentedButton, p: &mut Props) {
        let n = items::items(p.text(ITEMS)).len();
        p.set_text(SELECTION, &items::write_numbers((0..n).filter(|i| w.is_selected(*i))));
        p.set_index(SELECTED, w.chosen());
    }
    fn put(w: &mut SegmentedButton, prop: u32, p: &Props) -> bool {
        match prop {
            SELECTION => w.set_selected(&items::numbers(p.text(SELECTION))),
            SELECTED => w.set_selected(p.index(SELECTED).as_slice()),
            _ => return false,
        }
        true
    }
}

fn mode(p: &Props) -> SelectionMode {
    if p.on(MULTIPLE) { SelectionMode::Multiple } else { SelectionMode::Single }
}

struct ListK;
impl Kind for ListK {
    type W = List;
    fn build(p: &Props) -> List {
        let mut w = List::new(items::rows(p.text(ITEMS))).named(p.text(NAME)).mode(mode(p));
        if let Some(rows) = p.index(ROWS) {
            w = w.visible_rows(rows);
        }
        when!(w, p, BORDERLESS => frameless, SEPARATORS => separators, ROW_SURFACES => segmented);
        if let Some(Some(mark)) = pick(&[None, Some(RowMark::Check), Some(RowMark::Radio), Some(RowMark::Switch)], p, ROW_MARK) {
            w = w.marks(mark, p.on(MARK_AT_END));
        }
        w.select(&items::numbers(p.text(SELECTION)));
        w
    }
    fn read(w: &List, p: &mut Props) {
        p.set_text(SELECTION, &items::write_numbers(w.selection()));
        p.set_index(SELECTED, w.selection().first().copied());
    }
    fn put(w: &mut List, prop: u32, p: &Props) -> bool {
        match prop {
            SELECTION => w.select(&items::numbers(p.text(SELECTION))),
            SELECTED => w.select(p.index(SELECTED).as_slice()),
            ITEMS => {
                w.set_items(items::rows(p.text(ITEMS)));
                w.select(&items::numbers(p.text(SELECTION)));
            }
            _ => return false,
        }
        true
    }
}

struct TableK;
impl Kind for TableK {
    type W = Table;
    fn build(p: &Props) -> Table {
        let columns = items::columns(p.text(COLUMNS));
        let count = columns.len();
        let mut w = Table::new(columns).named(p.text(NAME)).mode(mode(p)).resizable(p.int(RESIZABLE).unwrap_or(1) != 0);
        if let Some(rows) = p.index(ROWS) {
            w = w.visible_rows(rows);
        }
        when!(w, p, BORDERLESS => frameless);
        w.set_rows(items::cells(p.text(ITEMS)));
        // the number of the column, from 1; negative goes down
        let sort = p.int(SORT).unwrap_or(0);
        if sort != 0 && sort.unsigned_abs() as usize <= count {
            w = w.sorted(sort.unsigned_abs() as usize - 1, sort > 0);
        }
        w.select(&items::numbers(p.text(SELECTION)));
        w
    }
    fn read(w: &Table, p: &mut Props) {
        p.set_text(SELECTION, &items::write_numbers(w.selection()));
        p.set_index(SELECTED, w.selection().first().copied());
        p.set_int(SORT, w.sort().map_or(0, |(c, up)| (c as i32 + 1) * if up { 1 } else { -1 }));
        // the widths the user gave
        let widths: Vec<i32> = w.columns().iter().map(|c| c.width).collect();
        let mut all = items::items(p.text(COLUMNS));
        if all.len() == widths.len() && all.iter().zip(&widths).any(|(i, w)| i.width != Some(*w)) {
            all.iter_mut().zip(&widths).for_each(|(i, w)| i.width = Some(*w));
            let text: Vec<String> = all.iter().map(|i| [i.text, "", "", "", "", "", "", &i.flags.to_string(), &i.width.unwrap_or(0).to_string()].join("\u{1F}")).collect();
            p.set_text(COLUMNS, &text.join("\u{1E}"));
        }
    }
    fn put(w: &mut Table, prop: u32, p: &Props) -> bool {
        match prop {
            SELECTION => w.select(&items::numbers(p.text(SELECTION))),
            SELECTED => w.select(p.index(SELECTED).as_slice()),
            ITEMS => {
                w.set_rows(items::cells(p.text(ITEMS)));
                w.select(&items::numbers(p.text(SELECTION)));
            }
            _ => return false,
        }
        true
    }
}

struct TreeK;
impl Kind for TreeK {
    type W = Tree;
    const LEVELS: bool = true;
    fn build(p: &Props) -> Tree {
        let mut w = Tree::new(items::tree(p.text(ITEMS))).named(p.text(NAME));
        if let Some(rows) = p.index(ROWS) {
            w = w.visible_rows(rows);
        }
        when!(w, p, BORDERLESS => frameless);
        w.select(p.int(SELECTED).filter(|v| *v >= 0).map(i32::cast_unsigned));
        w
    }
    fn read(w: &Tree, p: &mut Props) {
        p.set_int(SELECTED, w.selection().map_or(-1, u32::cast_signed));
        p.set_int(TOGGLED, w.toggled().map_or(-1, u32::cast_signed));
    }
    fn put(w: &mut Tree, prop: u32, p: &Props) -> bool {
        if prop == SELECTED {
            w.select(p.int(SELECTED).filter(|v| *v >= 0).map(i32::cast_unsigned));
        }
        prop == SELECTED
    }
}

struct TabsK;
impl Kind for TabsK {
    type W = Tabs;
    fn build(p: &Props) -> Tabs {
        let w = Tabs::items(items::tabs(p.text(ITEMS))).named(p.text(NAME)).selected(p.index(SELECTED).unwrap_or(0));
        if p.on(BORDERLESS) { w } else { w.with_area() }
    }
    fn read(w: &Tabs, p: &mut Props) {
        p.set_index(SELECTED, (!w.tabs().is_empty()).then(|| w.current()));
    }
    fn put(w: &mut Tabs, prop: u32, p: &Props) -> bool {
        if prop == SELECTED {
            w.set_selected(p.index(SELECTED).unwrap_or(0));
        }
        prop == SELECTED
    }
}

struct BreadcrumbK;
impl Kind for BreadcrumbK {
    type W = Breadcrumb;
    fn build(p: &Props) -> Breadcrumb {
        Breadcrumb::new(p.text(NAME), &items::labels(p.text(ITEMS)))
    }
}

/// The twelve months and the seven weekdays, from Monday, given as items. The
/// component wants names that live for ever: each language is kept once.
fn names(p: &Props) -> CalendarNames {
    static KEPT: Mutex<Vec<(String, CalendarNames)>> = Mutex::new(Vec::new());
    let text = p.text(ITEMS);
    let all = items::labels(text);
    let (Ok(mut kept), 19) = (KEPT.lock(), all.len()) else { return CalendarNames::ENGLISH };
    if let Some(k) = kept.iter().find(|k| k.0 == text) {
        return k.1;
    }
    let keep = |i: usize| -> &'static str { Box::leak(all[i].to_owned().into_boxed_str()) };
    let new = CalendarNames { months: std::array::from_fn(keep), weekdays: std::array::from_fn(|i| keep(12 + i)) };
    kept.push((text.into(), new));
    new
}

fn date(p: &Props, prop: u32) -> Option<Date> {
    p.int(prop).filter(|v| *v != NO_DATE).map(Date::from_days)
}

fn today(p: &Props) -> Date {
    date(p, TODAY).or(date(p, VALUE)).unwrap_or(Date::from_days(0))
}

struct DateFieldK;
impl Kind for DateFieldK {
    type W = DateField;
    fn build(p: &Props) -> DateField {
        let order = [DateOrder::Ymd, DateOrder::Dmy, DateOrder::Mdy];
        let mut w = DateField::new(p.text(LABEL), today(p)).helper(p.text(HELPER)).named(p.text(NAME));
        if let Some(order) = pick(&order, p, VARIANT) {
            // the separator is the first letter of the pattern
            let separator = p.text(PLACEHOLDER).chars().next().unwrap_or('/');
            w = w.format(DateFormat { order, separator });
        }
        with!(w, p, WIDTH => width);
        when!(w, p, REQUIRED => required);
        w = w.names(names(p)).limits(date(p, MIN).unwrap_or(Date::MIN), date(p, MAX).unwrap_or(Date::MAX));
        if let Some(day) = p.int(FIRST_WEEKDAY) {
            w = w.first_weekday(day.clamp(0, 6).cast_unsigned());
        }
        w.set_date(date(p, VALUE));
        w
    }
    fn read(w: &DateField, p: &mut Props) {
        p.set_int(VALUE, w.current().map_or(NO_DATE, Date::days));
        p.set_text(TEXT, w.value());
        p.set_int(OPEN, w.is_open().into());
    }
    fn put(w: &mut DateField, prop: u32, p: &Props) -> bool {
        match prop {
            VALUE => w.set_date(date(p, VALUE)),
            OPEN => {}
            _ => return false,
        }
        true
    }
}

struct CalendarK;
impl Kind for CalendarK {
    type W = Calendar;
    fn build(p: &Props) -> Calendar {
        let mut w = Calendar::new(today(p)).names(names(p)).today(today(p)).limits(date(p, MIN).unwrap_or(Date::MIN), date(p, MAX).unwrap_or(Date::MAX));
        if let Some(day) = p.int(FIRST_WEEKDAY) {
            w = w.first_weekday(day.clamp(0, 6).cast_unsigned());
        }
        w.selected(date(p, VALUE))
    }
    fn read(w: &Calendar, p: &mut Props) {
        p.set_int(VALUE, w.chosen().map_or(NO_DATE, Date::days));
    }
    fn put(w: &mut Calendar, prop: u32, p: &Props) -> bool {
        if prop == VALUE {
            w.set_selected(date(p, VALUE));
        }
        prop == VALUE
    }
}

struct MenuButtonK;
impl Kind for MenuButtonK {
    type W = MenuButton;
    const LEVELS: bool = true;
    fn build(p: &Props) -> MenuButton {
        let entries = items::menu(p.text(ITEMS));
        let mut w = if p.on(TOGGLE) { MenuButton::overflow(p.text(TEXT), entries) } else { MenuButton::new(p.text(TEXT), entries) };
        if let Some(kind) = pick(&BUTTONS, p, VARIANT) {
            w = w.kind(kind);
        }
        match icon(p) {
            Some(i) => w.icon(i),
            None => w,
        }
    }
    fn read(w: &MenuButton, p: &mut Props) {
        p.set_int(OPEN, w.is_open().into());
    }
    fn put(_: &mut MenuButton, prop: u32, _: &Props) -> bool {
        prop == OPEN
    }
}

struct MenuBarK;
impl Kind for MenuBarK {
    type W = MenuBar;
    const LEVELS: bool = true;
    fn build(p: &Props) -> MenuBar {
        MenuBar::new(items::menus(p.text(ITEMS))).named(p.text(NAME))
    }
}

struct ToolBarK;
impl Kind for ToolBarK {
    type W = ToolBar;
    fn build(p: &Props) -> ToolBar {
        let w = ToolBar::new(p.text(NAME), items::tools(p.text(ITEMS)));
        if p.on(BORDERLESS) { w.bare() } else { w }
    }
    fn read(w: &ToolBar, p: &mut Props) {
        p.set_text(SELECTION, &items::write_numbers(w.items().iter().enumerate().filter(|(_, t)| t.checked == Some(true)).map(|(i, _)| i)));
    }
    fn put(w: &mut ToolBar, prop: u32, p: &Props) -> bool {
        if prop == ITEMS {
            *w.items_mut() = items::tools(p.text(ITEMS));
        }
        prop == ITEMS
    }
}

struct StatusBarK;
impl Kind for StatusBarK {
    type W = StatusBar;
    fn build(p: &Props) -> StatusBar {
        let mut w = StatusBar::new(p.text(TEXT));
        for i in items::items(p.text(ITEMS)) {
            w = w.field(i.text, i.width);
        }
        when!(w, p, RESIZABLE => grip);
        w
    }
    fn put(w: &mut StatusBar, prop: u32, p: &Props) -> bool {
        if prop == TEXT {
            w.set_text(0, p.text(TEXT));
        }
        prop == TEXT
    }
}

struct SideBarK;
impl Kind for SideBarK {
    type W = SideBar;
    fn build(p: &Props) -> SideBar {
        let mut w = SideBar::new(p.text(NAME), items::places(p.text(ITEMS)));
        w = if p.int(VARIANT) == Some(1) { w.rail() } else { w.expanded() };
        w.set_selected(p.index(SELECTED));
        w
    }
    fn read(w: &SideBar, p: &mut Props) {
        p.set_index(SELECTED, w.current());
        p.set_index(TOGGLED, w.toggled());
    }
    fn put(w: &mut SideBar, prop: u32, p: &Props) -> bool {
        if prop == SELECTED {
            w.set_selected(p.index(SELECTED));
        }
        prop == SELECTED
    }
}

struct NavigationBarK;
impl Kind for NavigationBarK {
    type W = NavigationBar;
    fn build(p: &Props) -> NavigationBar {
        let mut w = NavigationBar::new(p.text(NAME), items::places(p.text(ITEMS)));
        w.set_selected(p.index(SELECTED));
        w
    }
    fn read(w: &NavigationBar, p: &mut Props) {
        p.set_index(SELECTED, w.current());
    }
    fn put(w: &mut NavigationBar, prop: u32, p: &Props) -> bool {
        if prop == SELECTED {
            w.set_selected(p.index(SELECTED));
        }
        prop == SELECTED
    }
}

struct TaskPaneK;
impl Kind for TaskPaneK {
    type W = TaskPane;
    fn build(p: &Props) -> TaskPane {
        TaskPane::new(p.text(NAME), items::tasks(p.text(ITEMS)))
    }
    fn read(w: &TaskPane, p: &mut Props) {
        p.set_index(TOGGLED, w.toggled());
    }
}

struct CardK;
impl Kind for CardK {
    type W = Card;
    fn build(p: &Props) -> Card {
        let mut w = Card::new(pick(&[CardKind::Filled, CardKind::Elevated, CardKind::Outlined], p, VARIANT).unwrap_or_default());
        w = if p.on(CLICKABLE) { w.clickable(p.text(NAME)) } else { w.name(p.text(NAME)) };
        with!(w, p, PAD => pad, GAP => gap);
        w
    }
}

struct GroupBoxK;
impl Kind for GroupBoxK {
    type W = GroupBox;
    fn build(p: &Props) -> GroupBox {
        let mut w = GroupBox::new(p.text(TEXT));
        with!(w, p, GAP => gap);
        w
    }
}

struct ExpanderK;
impl Kind for ExpanderK {
    type W = Expander;
    fn build(p: &Props) -> Expander {
        Expander::new(p.text(TEXT)).open(p.on(OPEN))
    }
    fn read(w: &Expander, p: &mut Props) {
        p.set_int(OPEN, w.is_open().into());
    }
    fn put(w: &mut Expander, prop: u32, p: &Props) -> bool {
        if prop == OPEN {
            w.set_open(p.on(OPEN));
        }
        prop == OPEN
    }
}

fn flex(p: &Props, w: Flex) -> Flex {
    w.pad(p.int(PAD).unwrap_or(0)).gap(p.int(GAP).unwrap_or(0))
}

struct ColumnK;
impl Kind for ColumnK {
    type W = Flex;
    fn build(p: &Props) -> Flex {
        flex(p, Flex::column())
    }
}

struct RowK;
impl Kind for RowK {
    type W = Flex;
    fn build(p: &Props) -> Flex {
        flex(p, Flex::row())
    }
}

/// Room for content of the host: it only has a place, which the host asks.
struct Slot {
    width: i32,
    height: i32,
}

impl Widget for Slot {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        (cx.px(self.width).min(max.0), cx.px(self.height).min(max.1))
    }
}

struct SlotK;
impl Kind for SlotK {
    type W = Slot;
    fn build(p: &Props) -> Slot {
        Slot { width: p.int(WIDTH).unwrap_or(0).max(0), height: p.int(HEIGHT).unwrap_or(0).max(0) }
    }
}

/// The menu of a right click, at a point of the surface.
pub fn context_menu(ui: &mut Ui, items: &str, name: &str, x: i32, y: i32) -> NodeId {
    let entries: Vec<MenuEntry> = items::menu(items);
    ui.open_layer(Box::new(MenuPopup::new(entries).named(name)), MenuPopup::layer_at(x, y), None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positions_in_units() {
        let text = "aé😀b";
        for (b, u) in [(0, 0), (1, 1), (3, 2), (7, 4), (8, 5)] {
            assert_eq!((units(text, b), bytes(text, u)), (u, b));
        }
        // past the end, and in the middle of a character
        assert_eq!((bytes(text, 99), bytes(text, 3)), (8, 3));
    }

    #[test]
    fn numbers_are_in_order() {
        assert!(KINDS.iter().enumerate().all(|(i, k)| k.id as usize == i + 1));
    }
}
