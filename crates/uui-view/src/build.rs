// SPDX-License-Identifier: MPL-2.0 AND Apache-2.0
//
// `div`, `child`, `children`, `hover`, `active`, `focus`, `group`,
// `group_hover`, `id` and `tooltip` have the names they have in GPUI
// (crates/gpui/src/elements/div.rs), Copyright 2022 - 2025 Zed Industries,
// Inc., Apache-2.0: the text of the licence is in ORIGEM.md. This file was
// changed from it: only the names are the same, and the code was written here.

//! Boxes before they go to the tree.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use core::any::Any;

use uui_controls::Icon;
use uui_core::{Action, Move, NodeId, Role, Ui, Widget};

use crate::icon::{Glyph, icon};
use crate::layout::{NO_DISPLAY, SCROLL, at};
use crate::len::Len;
use crate::style::{Arranged, Arrangement, Fluent, Look, Painted, Style, Worded};
use crate::text::{Text, Words, text};
use crate::view::{Styled, When};

/// Names a node while it is built, to find its id after.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Key(&'static str, usize);

impl From<&'static str> for Key {
    fn from(name: &'static str) -> Key {
        Key(name, 0)
    }
}

impl From<(&'static str, usize)> for Key {
    fn from((name, index): (&'static str, usize)) -> Key {
        Key(name, index)
    }
}

/// The ids of the nodes that were given a key.
#[derive(Clone, Debug)]
pub struct Ids {
    /// The outermost node.
    pub root: NodeId,
    named: Vec<(Key, NodeId)>,
}

impl Ids {
    /// The id of a node, when one has this key.
    pub fn find(&self, key: impl Into<Key>) -> Option<NodeId> {
        let key = key.into();
        self.named.iter().find(|n| n.0 == key).map(|n| n.1)
    }

    /// The id of a node: `ids.get("total")`, `ids.get(("row", 3))`.
    ///
    /// # Panics
    /// When nothing was built with this key: it is a mistake in the source.
    #[track_caller]
    pub fn get(&self, key: impl Into<Key>) -> NodeId {
        let key = key.into();
        self.find_key(key).unwrap_or_else(|| panic!("nothing has the id {key:?}"))
    }

    fn find_key(&self, key: Key) -> Option<NodeId> {
        self.named.iter().find(|n| n.0 == key).map(|n| n.1)
    }

    /// The key a node was built with, to tell which one an event is from.
    pub fn key_of(&self, id: NodeId) -> Option<(&'static str, usize)> {
        self.named.iter().find(|n| n.1 == id).map(|n| (n.0.0, n.0.1))
    }
}

/// Anything that goes inside a box: a box, a text, an icon or a component, with
/// what is inside it.
pub struct Element {
    widget: Box<dyn Widget>,
    children: Vec<Element>,
    key: Option<Key>,
    grow: u16,
    enabled: bool,
}

impl Element {
    fn new(widget: Box<dyn Widget>) -> Element {
        Element { widget, children: Vec::new(), key: None, grow: 0, enabled: true }
    }

    /// Its id is found with this key after it is built ([`Ids`]).
    pub fn id(mut self, key: impl Into<Key>) -> Element {
        self.key = Some(key.into());
        self
    }

    /// Disables it and everything inside it, or not.
    pub fn enabled(mut self, on: bool) -> Element {
        self.enabled = on;
        self
    }

    /// Share of the free space a component takes, as in [`Ui::set_grow`]. It
    /// then shrinks too. For a box it is [`Arranged::flex_grow`].
    pub fn grow(mut self, share: u16) -> Element {
        let widget: &mut dyn Any = &mut *self.widget;
        match widget.downcast_mut::<Styled>() {
            Some(view) => view.layout.bytes[at::GROW] = share.min(255) as u8,
            None => self.grow = share,
        }
        self
    }

    /// Something inside a component that takes children, such as a group box.
    pub fn child<M>(mut self, child: impl IntoElement<M>) -> Element {
        self.children.push(child.into_element());
        self
    }

    fn add(mut self, ui: &mut Ui, parent: NodeId, around: Option<Words>, named: &mut Vec<(Key, NodeId)>) -> NodeId {
        let words = around.unwrap_or_default();
        let widget: &mut dyn Any = &mut *self.widget;
        let mut inside = None;
        let mut parent = parent;
        if let Some(view) = widget.downcast_mut::<Styled>() {
            view.all_words = view.words.over(words);
            inside = Some(view.all_words);
            if around.is_none() && (view.layout.is_item() || view.extra.as_ref().is_some_and(|e| !e.wider.is_empty())) {
                // the container is of another kind and knows nothing of widths
                // and margins: a box around it does
                let grow = view.layout.bytes[at::GROW];
                let mut host = Styled { all_words: words, ..Styled::default() };
                host.layout = host.layout.column();
                parent = ui.add(parent, host);
                ui.set_grow(parent, grow.into());
                view.inside = true;
            } else {
                view.inside = around.is_some();
                if around.is_none() {
                    self.grow = view.layout.bytes[at::GROW].into();
                }
            }
        } else if let Some(text) = widget.downcast_mut::<Text>() {
            text.words = text.words.over(words);
        }
        let shown = shows(&*self.widget);
        let id = ui.add_boxed(parent, self.widget);
        if !shown {
            ui.set_visible(id, false);
        }
        if self.grow > 0 {
            ui.set_grow(id, self.grow);
        }
        if !self.enabled {
            ui.set_enabled(id, false);
        }
        named.extend(self.key.map(|k| (k, id)));
        for child in self.children {
            child.add(ui, id, inside, named);
        }
        id
    }
}

/// What goes in [`Div::child`]. `M` only tells the kinds apart: a string, an
/// icon, a box, and any [`Widget`].
pub trait IntoElement<M>: Sized {
    /// Makes an element of it.
    fn into_element(self) -> Element;

    /// Its id is found with this key after it is built ([`Ids`]).
    fn id(self, key: impl Into<Key>) -> Element {
        self.into_element().id(key)
    }

    /// Share of the free space it takes ([`Element::grow`]).
    fn grow(self, share: u16) -> Element {
        self.into_element().grow(share)
    }
}

/// Kinds of [`IntoElement`].
pub mod kind {
    /// A string.
    pub struct Words;
    /// An icon.
    pub struct Mark;
    /// What this crate builds.
    pub struct Built;
    /// A component.
    pub struct Component;
}

impl IntoElement<kind::Words> for &str {
    fn into_element(self) -> Element {
        Element::new(Box::new(text(self)))
    }
}

impl IntoElement<kind::Words> for String {
    fn into_element(self) -> Element {
        Element::new(Box::new(text(&self)))
    }
}

impl IntoElement<kind::Mark> for Icon {
    fn into_element(self) -> Element {
        Element::new(Box::<Glyph>::new(icon(self)))
    }
}

impl IntoElement<kind::Built> for Element {
    fn into_element(self) -> Element {
        self
    }
}

impl IntoElement<kind::Built> for Div {
    fn into_element(self) -> Element {
        Element { widget: self.view, children: self.children, key: self.key, grow: 0, enabled: self.enabled }
    }
}

impl<W: Widget> IntoElement<kind::Component> for W {
    fn into_element(self) -> Element {
        Element::new(Box::new(self))
    }
}

/// A box being described. See the page `docs/styling.md`.
#[must_use = "a box does nothing until it is a child of another or is built"]
pub struct Div {
    view: Box<Styled>,
    children: Vec<Element>,
    key: Option<Key>,
    enabled: bool,
}

/// A box: a block, with its children one below the other.
pub fn div() -> Div {
    Div { view: Box::default(), children: Vec::new(), key: None, enabled: true }
}

/// A row with its children in the middle of its height.
pub fn h_flex() -> Div {
    div().flex_row().items_center()
}

/// A column that may share its height.
pub fn v_flex() -> Div {
    div().flex_col()
}

impl Div {
    /// Something inside it: a string, an icon, another box or any component.
    pub fn child<M>(mut self, child: impl IntoElement<M>) -> Div {
        self.children.push(child.into_element());
        self
    }

    /// Several of a kind, or an [`Option`].
    pub fn children<M, C: IntoElement<M>>(mut self, children: impl IntoIterator<Item = C>) -> Div {
        self.children.extend(children.into_iter().map(C::into_element));
        self
    }

    /// Its id is found with this key after it is built ([`Ids`]).
    pub fn id(mut self, key: impl Into<Key>) -> Div {
        self.key = Some(key.into());
        self
    }

    /// Puts a [`Style`] over what it has.
    pub fn style(mut self, style: Style) -> Div {
        self.view.apply(&style);
        self
    }

    /// Its look under the pointer. When the pointer is over something inside it
    /// that lights up too, only that one does.
    pub fn hover(self, f: impl FnOnce(Look) -> Look) -> Div {
        self.look_when(When::Hover, f)
    }

    /// Its look while it is held down.
    pub fn active(self, f: impl FnOnce(Look) -> Look) -> Div {
        self.look_when(When::Active, f)
    }

    /// Its look with the keyboard focus, in place of the mark it has without
    /// this. It is only shown after the keyboard was used.
    pub fn focus(self, f: impl FnOnce(Look) -> Look) -> Div {
        self.look_when(When::Focus, f)
    }

    /// Its look when it, or something around it, is disabled. Without a colour
    /// for them here, the texts take the one the theme has for disabled text.
    pub fn disabled(self, f: impl FnOnce(Look) -> Look) -> Div {
        self.look_when(When::Disabled, f)
    }

    /// Its look when the pointer is over the nearest [`Div::group`] around it.
    pub fn group_hover(self, f: impl FnOnce(Look) -> Look) -> Div {
        self.look_when(When::GroupHover, f)
    }

    /// The colours of the background, of the tint and of the border go from one state to another in
    /// 150 ms, in place of changing at once: the name and the values are those of Tailwind. The rest of a
    /// look, the colour of the texts included, is there at once.
    pub fn transition(self) -> Div {
        self.transition_with(Move::bezier(150, [400, 0, 200, 1000]))
    }

    /// The same in a time and along a curve of the app. The settings of movement of the user
    /// hold for it: `uui.motion` and `uui.motion.state`.
    pub fn transition_with(mut self, how: Move) -> Div {
        self.view.extra().transition = Some(how);
        self
    }

    fn look_when(mut self, when: When, f: impl FnOnce(Look) -> Look) -> Div {
        self.view.put_look(when, f(Look::default()));
        self
    }

    /// What is inside follows the pointer over it, with [`Div::group_hover`].
    pub fn group(mut self) -> Div {
        self.view.extra().group = true;
        self
    }

    /// Its arrangement when the window is at least 640 logical pixels wide.
    pub fn sm(self, f: impl FnOnce(Arrangement) -> Arrangement) -> Div {
        self.from_width(640, f)
    }

    /// The same from 768 on.
    pub fn md(self, f: impl FnOnce(Arrangement) -> Arrangement) -> Div {
        self.from_width(768, f)
    }

    /// The same from 1024 on.
    pub fn lg(self, f: impl FnOnce(Arrangement) -> Arrangement) -> Div {
        self.from_width(1024, f)
    }

    /// The same from 1280 on.
    pub fn xl(self, f: impl FnOnce(Arrangement) -> Arrangement) -> Div {
        self.from_width(1280, f)
    }

    /// Its arrangement from a width of the window on, in logical pixels. The
    /// widest that fits wins, in any order in the source.
    pub fn from_width(mut self, width: i16, f: impl FnOnce(Arrangement) -> Arrangement) -> Div {
        let patch = f(Arrangement::default()).0;
        let wider = &mut self.view.extra().wider;
        let at = wider.partition_point(|w| w.0 <= width);
        wider.insert(at, (width, patch));
        self
    }

    /// It can be pressed, with the pointer, Enter, Space or a screen reader, and
    /// emits [`Action::Click`].
    pub fn clickable(mut self) -> Div {
        self.view.extra().press = Some(Action::Click);
        self
    }

    /// The same, but emits [`Action::Command`] with this number.
    pub fn command(mut self, command: u32) -> Div {
        self.view.extra().press = Some(Action::Command(command));
        self
    }

    /// Disables it and everything inside it, or not; later, use
    /// [`Ui::set_enabled`].
    pub fn enabled(mut self, on: bool) -> Div {
        self.enabled = on;
        self
    }

    /// Text shown when the pointer rests on it.
    pub fn tooltip(mut self, text: &str) -> Div {
        self.view.extra().tip = text.into();
        self
    }

    /// What a screen reader says of it. Without this, a box that can be pressed
    /// is told by the texts inside it.
    pub fn aria_label(mut self, name: &str) -> Div {
        self.view.extra().name = name.into();
        self
    }

    /// It is on or off, for a screen reader: a button that stays down. One that
    /// is chosen among several also needs [`Role::Radio`], in a box with a name.
    /// The look is a [`Style`] of yours, and the app changes both
    /// ([`Styled::set_checked`]).
    pub fn checked(mut self, on: bool) -> Div {
        self.view.set_checked(on);
        self
    }

    /// What it is for a screen reader. One that can be pressed is a button, and
    /// one with a name is a group.
    pub fn role(mut self, role: Role) -> Div {
        self.view.extra().role = role;
        self
    }

    /// It is a heading, from 1, the title of the screen, to 6. It only tells:
    /// the look is that of the text.
    pub fn heading(mut self, level: u32) -> Div {
        self.view.extra().level = Some(level.clamp(1, 6));
        self
    }

    /// Texts stay in one line, cut with an ellipsis, and the box may be
    /// narrower than they are.
    pub fn truncate(self) -> Div {
        self.overflow_hidden().text_ellipsis()
    }

    /// Puts it in the tree, as the last child of `parent`, and gives its id.
    pub fn build(self, ui: &mut Ui, parent: NodeId) -> NodeId {
        self.build_ids(ui, parent).root
    }

    /// The same, with the ids of what was given a key.
    pub fn build_ids(self, ui: &mut Ui, parent: NodeId) -> Ids {
        let around = ui.get::<Styled>(parent).map(|v| v.all_words);
        let mut named = Vec::new();
        let root = self.into_element().add(ui, parent, around, &mut named);
        Ids { root, named }
    }
}

impl Arranged for Div {
    fn put_lens(mut self, at: &[usize], v: Len) -> Div {
        at.iter().for_each(|i| self.view.layout.lens[*i] = v);
        self
    }

    fn put_byte(mut self, at: usize, v: u8) -> Div {
        self.view.put_byte(at, v);
        self
    }
}

impl Styled {
    fn put_byte(&mut self, at: usize, v: u8) {
        self.layout.bytes[at] = v;
        if at == at::OVERFLOW && v == SCROLL {
            // where it keeps the scroll bar
            self.extra();
        }
    }

    fn apply(&mut self, style: &Style) {
        style.patch.apply(&mut self.layout);
        if self.layout.is(at::OVERFLOW, SCROLL) {
            self.extra();
        }
        self.look = style.look.over(self.look);
        self.words = style.words.over(self.words);
    }
}

impl Painted for Div {
    fn look(&mut self) -> &mut Look {
        &mut self.view.look
    }
}

#[allow(private_interfaces)]
impl Worded for Div {
    fn words(&mut self) -> &mut Words {
        &mut self.view.words
    }
}

impl Fluent for Div {}
impl Fluent for Element {}

/// Puts a style over that of a box already in the tree; false when the node is
/// not a box. The texts inside follow it.
///
/// A box put directly in a container of another kind (a `Flex`) has no width,
/// margin or alignment of its own unless it had one when it was built.
pub fn restyle(ui: &mut Ui, id: NodeId, f: impl FnOnce(Style) -> Style) -> bool {
    let style = f(Style::default());
    let Some(view) = ui.get_mut::<Styled>(id) else { return false };
    let before = shows(view);
    view.apply(&style);
    let now = shows(view);
    if style.words != Words::default() {
        let before = view.all_words;
        // what comes from above did not change
        view.all_words = style.words.over(before);
        let words = view.all_words;
        hand_down(ui, id, words);
    }
    if now != before {
        ui.set_visible(id, now);
    }
    true
}

/// False for a box that is not there, when its container is of another kind and
/// does not know: the tree hides it.
fn shows(widget: &dyn Widget) -> bool {
    let widget: &dyn Any = widget;
    widget.downcast_ref::<Styled>().is_none_or(|v| v.inside || !v.layout.is(at::DISPLAY, NO_DISPLAY))
}

/// Gives the texts under a box the font they inherit.
fn hand_down(ui: &mut Ui, id: NodeId, words: Words) {
    for child in ui.children(id).to_vec() {
        if ui.get::<Styled>(child).is_some() {
            let Some(view) = ui.get_mut::<Styled>(child) else { continue };
            view.all_words = view.words.over(words);
            let words = view.all_words;
            hand_down(ui, child, words);
        } else if ui.get::<Text>(child).is_some()
            && let Some(text) = ui.get_mut::<Text>(child)
        {
            text.words = words;
        }
    }
}
