// SPDX-License-Identifier: MPL-2.0

//! Tabs (WAI-ARIA "Tabs" pattern, automatic activation).
//!
//! The children of a [`Tabs`] are its panels, one per tab, added with
//! [`Tabs::add_panel`]; only the selected one is placed, which
//! hides the others. Each is told as the panel of its tab.

use alloc::boxed::Box;
use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;

use uui_controls::items::{Pointer, Track, Typed, key_step};
use uui_controls::{Icon, draw_icon};
use uui_core::shape::{contains, intersect, is_empty};
use uui_core::*;

use crate::kept::{Kept, lined, painted};

/// One tab.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TabItem {
    /// Text.
    pub label: String,
    /// Icon before the text.
    pub icon: Option<Icon>,
    /// A disabled tab is skipped.
    pub enabled: bool,
    /// The keyboard goes to it without choosing it.
    pub waits: bool,
    /// The colour of its text, and of the mark below it when it is chosen, when it is not that of the others.
    pub color: Option<Rgb>,
}

impl TabItem {
    /// A tab with a label.
    pub fn new(label: &str) -> TabItem {
        TabItem { label: label.into(), icon: None, enabled: true, waits: false, color: None }
    }

    /// Sets the icon.
    pub fn icon(mut self, icon: Icon) -> TabItem {
        self.icon = Some(icon);
        self
    }

    /// The arrows, typing and focus put the keyboard on this tab without choosing it; Enter, Space or a press chooses
    /// it. For a tab that does something when it is chosen.
    pub fn waits(mut self, on: bool) -> TabItem {
        self.waits = on;
        self
    }

    /// Enables or disables it.
    pub fn enabled(mut self, on: bool) -> TabItem {
        self.enabled = on;
        self
    }
}

impl From<&str> for TabItem {
    fn from(label: &str) -> TabItem {
        TabItem::new(label)
    }
}

/// A row of tabs and the panel of the selected one. Emits `Select(i)`.
///
/// There may be none chosen ([`Tabs::set_none`]), and no panel then.
///
/// A tab is not a container. For the user to rename one the app asks for [`Tabs::editable`], and puts a field over it with
/// [`Tabs::open_field`].
#[derive(Clone, Debug, Default)]
pub struct Tabs {
    items: Vec<TabItem>,
    selected: usize,
    /// No tab is chosen; [`Tabs::selected`] is where it was.
    none: bool,
    /// Paints no line of its own under the tabs.
    bare: bool,
    /// What the row keeps clear of in its rectangle.
    margins: [i32; 4],
    /// The tab the keyboard is on, when it is not the chosen one.
    keyboard: Option<usize>,
    /// The tab with a menu that is open.
    opened: Option<usize>,
    panels: Vec<NodeId>,
    /// One area for all the tabs, whose content the app changes.
    area: bool,
    /// Two clicks on a tab, and its menu, are of the app.
    editable: bool,
    name: String,
    track: Track,
    typed: Typed,
    focused: bool,
    places: Kept<Vec<Spot>>,
}

/// What a panel is in for assistive technology: it has the name of its tab.
struct Panel(String);

impl Widget for Panel {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        cx.children().into_iter().map(|c| cx.child(c, max)).fold((0, 0), |a, b| (a.0.max(b.0), a.1.max(b.1)))
    }

    fn access(&self) -> Access {
        Access::new(Role::TabPanel, &self.0)
    }
}

/// The narrowest field over a tab, in logical pixels.
const FIELD: i32 = 120;

/// A field that is over a tab: see [`Tabs::open_field`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TabField {
    /// What holds the field; [`Ui::close_layer`] takes it away.
    pub layer: NodeId,
    /// The field.
    pub field: NodeId,
}

/// What is under the field, as large as the tab at least.
struct Over(Extent);

impl Widget for Over {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let w = self.0.0.max(cx.px(FIELD)).min(max.0);
        let h = cx.kids().map(|k| cx.child(k, (w, max.1)).1).max().unwrap_or(0);
        (w, h.max(self.0.1).min(max.1))
    }

    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        for k in cx.kids() {
            let h = cx.child(k, (r[2] - r[0], r[3] - r[1])).1;
            let y = mid(r[1], r[3], h);
            cx.place(k, [r[0], y, r[2], y + h]);
        }
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        // some fields have no background, and the tab would show
        let color = cx.color(ColorRole::Window);
        cx.target.fill(cx.rect, color);
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        match event {
            Event::Key(Key::Enter, _) => cx.emit(Action::Click),
            Event::Key(Key::Escape, _) => cx.close(),
            _ => return false,
        }
        true
    }

    /// It is in the place of the tab, and does not open as a menu.
    fn surface(&self) -> Option<Part> {
        Some(Part::Common(Common::Field { kind: FieldKind::Outlined, notch: None }))
    }
}

/// The tabs of a ribbon are segments with a mark in this theme.
fn has_marks(env: &Env) -> bool {
    env.style.tools().tabs == RibbonTabs::Marked
}

/// Width of a label; with `marks`, that of the wider of its two fonts, so that nothing moves when the tab is chosen.
fn label_width(env: &mut Env, role: TextRole, marks: bool, label: &str) -> i32 {
    let w = env.width(role, label);
    if marks { w.max(env.width(TextRole::Strong, label)) } else { w }
}

/// Gives `left` to the tabs, or takes it from them, the same for each: what goes is the space around the texts, and no text is cut before
/// another.
fn share(widths: &mut [i32], mut left: i32) {
    let n = widths.len();
    for (i, w) in widths.iter_mut().enumerate() {
        let part = left / (n - i) as i32;
        *w = (*w + part).max(1);
        left -= part;
    }
}

/// Where a tab goes, and the width of its label.
#[derive(Clone, Copy, Debug)]
struct Spot {
    rect: Rect,
    label: i32,
}

impl Tabs {
    /// Tabs with the first one selected.
    pub fn new(labels: &[&str]) -> Tabs {
        Tabs::items(labels.iter().map(|l| TabItem::new(l)).collect())
    }

    /// Tabs from items.
    pub fn items(items: Vec<TabItem>) -> Tabs {
        Tabs { items, ..Tabs::default() }
    }

    /// Paints no background of its own behind the row, for tabs on something else: those of a ribbon, which look as
    /// [`ToolShape::tabs`] says.
    pub fn bare(mut self) -> Tabs {
        self.bare = true;
        self
    }

    /// The tab whose menu the component that holds the tabs has open. In a ribbon whose tabs are texts with a mark it looks as the open
    /// title of a menu bar does, and not as a tab under the pointer; elsewhere it is as the others.
    pub fn set_opened(&mut self, tab: Option<usize>) {
        self.opened = tab;
    }

    /// The colour of the text of tab `i`, and of the mark below it, for one that is not as the others; `None` is that of the theme.
    pub fn set_color(&mut self, i: usize, color: Option<Rgb>) {
        if let Some(t) = self.items.get_mut(i) {
            t.color = color;
        }
    }

    /// The row keeps clear of this much of its rectangle, in display pixels: at the start, the top, the end and the
    /// bottom. For a component that holds the tabs and gives them all of its own rectangle, so that what moves in them
    /// is placed from the corner the tree knows.
    pub fn set_margins(&mut self, margins: [i32; 4]) {
        if margins != self.margins {
            self.margins = margins;
            self.places.clear();
        }
    }

    /// Forgets where the tabs are, for the component that holds them, when what they are measured with changed, as the fonts.
    pub fn forget(&self) {
        self.places.clear();
    }

    fn within(&self, r: Rect) -> Rect {
        let [a, b, c, d] = self.margins;
        [r[0] + a, r[1] + b, r[2] - c, r[3] - d]
    }

    /// Accessible name.
    pub fn named(mut self, name: &str) -> Tabs {
        self.name = name.into();
        self
    }

    /// Starts with tab `i` selected.
    pub fn selected(mut self, i: usize) -> Tabs {
        self.set_selected(i);
        self
    }

    /// Draws the panel although there is none: any child added to the tabs is in
    /// it whatever the tab, and the app changes what it shows.
    pub fn with_area(mut self) -> Tabs {
        self.area = true;
        self
    }

    /// Tells the app of two clicks on a tab ([`Action::DoubleClick`]), and that the menu of one is asked for
    /// ([`Action::Menu`]), with the secondary button or Shift+F10. Both come after the tab is chosen.
    pub fn editable(mut self) -> Tabs {
        self.editable = true;
        self
    }

    /// The selected tab; with none chosen, the one that was.
    pub fn current(&self) -> usize {
        self.selected
    }

    /// The selected tab, if there is one.
    pub fn chosen(&self) -> Option<usize> {
        (!self.none && !self.items.is_empty()).then_some(self.selected)
    }

    /// The tab the keyboard is on.
    pub fn marked(&self) -> usize {
        self.keyboard.unwrap_or(self.selected)
    }

    /// Selects a tab, without emitting.
    pub fn set_selected(&mut self, i: usize) {
        self.selected = i.min(self.items.len().saturating_sub(1));
        (self.none, self.keyboard) = (false, None);
    }

    /// Leaves no tab selected, without emitting.
    pub fn set_none(&mut self) {
        (self.none, self.keyboard) = (true, None);
    }

    /// The tabs.
    pub fn tabs(&self) -> &[TabItem] {
        &self.items
    }

    /// Adds the panel of the next tab under `tabs`.
    pub fn add_panel(ui: &mut Ui, tabs: NodeId, panel: impl Widget) -> NodeId {
        let name = ui.get::<Tabs>(tabs).and_then(|t| t.items.get(t.panels.len())).map_or_else(String::new, |t| t.label.clone());
        let holder = ui.add(tabs, Panel(name));
        if let Some(t) = ui.get_mut::<Tabs>(tabs) {
            t.panels.push(holder);
        }
        ui.add(holder, panel)
    }

    /// Changes the label of a tab, and the name of its panel.
    pub fn set_label(ui: &mut Ui, tabs: NodeId, i: usize, label: &str) {
        let Some(t) = ui.get_mut::<Tabs>(tabs) else { return };
        let Some(item) = t.items.get_mut(i) else { return };
        item.label = label.into();
        t.places.clear();
        if let Some(panel) = t.panels.get(i).copied()
            && let Some(panel) = ui.get_mut::<Panel>(panel)
        {
            panel.0 = label.into();
        }
    }

    /// What shows of a tab, on the screen as [`Ui::rect`] tells it; `None` when nothing does.
    pub fn tab_rect(ui: &mut Ui, tabs: NodeId, i: usize) -> Option<Rect> {
        ui.layout();
        let r = ui.rect(tabs);
        // the tabs may have moved as a whole after they were placed
        let (from, spots) = ui.get::<Tabs>(tabs)?.places.last_in()?;
        let q = spots.get(i)?.rect;
        let (a, b) = (q[0] - from[0], q[2] - from[0]);
        let (a, b) = if ui.is_rtl() { (r[2] - b, r[2] - a) } else { (r[0] + a, r[0] + b) };
        let q = [a, r[1] + q[1] - from[1], b, r[1] + q[3] - from[1]];
        let seen = ui.visible_part(tabs, intersect(q, r));
        (!is_empty(seen)).then_some(seen)
    }

    /// Puts a field over a tab, with the keyboard in it, for the app to rename the tab. `None` when the tab does not show.
    ///
    /// The field tells what it always does, such as [`Action::Edit`]: the app keeps the text then. Of the rest:
    ///
    /// - Enter gives [`Action::Click`] of [`TabField::layer`], and the app closes that, or leaves it for the user to correct;
    /// - a press elsewhere closes it, and gives [`Action::Dismiss`] of the layer: the field is gone by then;
    /// - Escape closes it, and gives nothing.
    ///
    /// The focus goes back to the tabs.
    pub fn open_field(ui: &mut Ui, tabs: NodeId, i: usize, field: impl Widget) -> Option<TabField> {
        let r = Tabs::tab_rect(ui, tabs, i)?;
        ui.focus_on(Some(tabs));
        let how = Layer { anchor: Anchor::Over { r, up: 0 }, modal: false, light: true, takes_focus: true };
        let layer = ui.open_layer(Box::new(Over((r[2] - r[0], r[3] - r[1]))), how, None);
        let field = ui.add(layer, field);
        ui.layout();
        Some(TabField { layer, field })
    }

    /// The row of a ribbon is made of segments, each as wide as its text, with a mark on the chosen one.
    fn marks(&self, env: &Env) -> bool {
        self.bare && has_marks(env)
    }

    /// The tabs are segments, in a group or alone.
    fn segments(&self, env: &Env) -> bool {
        env.style.tabs() == TabLayout::Segmented || self.marks(env)
    }

    /// Text of the labels.
    fn text(&self, env: &Env) -> TextRole {
        if self.segments(env) { TextRole::Segment } else { TextRole::Tab }
    }

    /// Height of the row of tabs.
    fn height(&self, env: &Env) -> i32 {
        lined(env, Size::Tab, self.text(env))
    }

    fn strip(&self, env: &Env, r: Rect) -> Rect {
        [r[0], r[1], r[2], (r[1] + self.height(env)).min(r[3])]
    }

    /// Width of a tab of a [bare](Tabs::bare) row with only a label.
    pub fn bare_width(env: &mut Env, label: &str) -> i32 {
        let role = if env.style.tabs() == TabLayout::Segmented || has_marks(env) { TextRole::Segment } else { TextRole::Tab };
        2 * env.size(Size::TabPad) + label_width(env, role, has_marks(env), label)
    }

    /// Space between the row and the panel: segments are not joined to it.
    fn apart(env: &Env) -> i32 {
        if env.style.tabs() == TabLayout::Segmented { env.size(Size::Gap) } else { 0 }
    }

    /// Widths of a tab and of its label.
    fn natural(&self, env: &mut Env, t: &TabItem) -> (i32, i32) {
        let label = label_width(env, self.text(env), self.marks(env), &t.label);
        let icon = t.icon.map_or(0, |_| env.size(Size::Icon) + env.size(Size::Gap));
        (2 * env.size(Size::TabPad) + label + icon, label)
    }

    fn spots(&self, env: &mut Env, r: Rect) -> Rc<Vec<Spot>> {
        self.places.get(r, || {
            let strip = self.strip(env, self.within(r));
            let n = self.items.len() as i32;
            if n == 0 {
                return Vec::new();
            }
            let room = strip[2] - strip[0];
            let (mut widths, labels): (Vec<i32>, Vec<i32>) = self.items.iter().map(|t| self.natural(env, t)).unzip();
            let (mut x, mut y0, mut y1) = (strip[0], strip[1], strip[3]);
            match env.style.tabs() {
                TabLayout::Attached => {
                    let sum: i32 = widths.iter().sum();
                    if sum > room && self.bare {
                        share(&mut widths, room - sum);
                    } else if sum > room && sum > 0 {
                        widths.iter_mut().for_each(|w| *w = *w * room / sum);
                    }
                }
                TabLayout::Spread => {
                    let mut left = room;
                    for (i, w) in widths.iter_mut().enumerate() {
                        *w = left / (n - i as i32);
                        left -= *w;
                    }
                }
                TabLayout::Segmented => {
                    let w = widths.iter().copied().max().unwrap_or(0);
                    if self.bare && w * n > room {
                        // those of a ribbon have no room to be equal: a short one gives what a long one needs
                        let sum: i32 = widths.iter().sum();
                        share(&mut widths, room - sum);
                    } else {
                        widths.fill(w.min(room / n));
                    }
                    x = mid(strip[0], strip[2], widths.iter().sum());
                    let h = env.row(Size::Segment, TextRole::Segment).min(y1 - y0);
                    y0 = mid(y0, y1, h);
                    y1 = y0 + h;
                }
            }
            let mut place = |(w, label)| {
                x += w;
                Spot { rect: [x - w, y0, x, y1], label }
            };
            widths.into_iter().zip(labels).map(&mut place).collect()
        })
    }

    /// The part of the area inside the frame that the theme paints around it.
    fn inside(&self, env: &Env, r: Rect) -> Rect {
        if self.area { env.content(Part::Common(Common::TabPanel), r, State::NONE) } else { r }
    }

    /// The mark of the selected one, in a theme that has it apart.
    fn paint_mark(&self, cx: &mut Paint<'_>, mark: Mark, spots: &[Spot]) -> Option<Rect> {
        let still = cx.state.at_rest();
        let state = self.track.state(cx.state, still, self.selected).when(cx.state.has(State::FOCUSED) && self.marked() == self.selected, State::FOCUSED);
        cx.mark(mark, self.chosen().and_then(|i| spots.get(i).map(|s| (i, s.rect))), state)
    }

    /// The mark below the chosen tab of a ribbon, as wide as the theme says and in its middle.
    fn paint_ribbon_mark(&self, cx: &mut Paint<'_>, spots: &[Spot]) {
        let (w, h) = cx.env.preferred(Part::Common(Common::Mark(Mark::RibbonTab))).unwrap_or((cx.px(16), cx.px(3)));
        let under = |r: Rect| {
            let room = r[2] - r[0];
            // one more where it would not be in the middle
            let w = (w + ((room - w) & 1)).min(room);
            let x = mid(r[0], r[2], w);
            [x, (r[3] - h).max(r[1]), x + w, r[3]]
        };
        let state = self.track.state(cx.state, cx.state.at_rest(), self.selected);
        cx.mark(Mark::RibbonTab, self.chosen().and_then(|i| spots.get(i).map(|s| (i, under(s.rect)))), state);
    }

    /// Puts the keyboard on a tab: it is chosen with that, unless it waits.
    fn go(&mut self, cx: &mut EventCx<'_>, i: usize) {
        if self.items.get(i).is_some_and(|t| t.enabled && t.waits) {
            self.put(cx, Some(i).filter(|i| Some(*i) != self.chosen()));
        } else {
            self.put(cx, None);
            self.choose(cx, i);
        }
    }

    /// The keyboard is on this tab; `None` is on the chosen one.
    fn put(&mut self, cx: &mut EventCx<'_>, keyboard: Option<usize>) {
        if keyboard != self.keyboard {
            let spots = self.spots(cx.env, cx.rect);
            let before = self.marked();
            self.keyboard = keyboard;
            for i in [before, self.marked()] {
                if let Some(s) = spots.get(i) {
                    cx.redraw_in(shape::inset(s.rect, -cx.spill()));
                }
            }
        }
    }

    /// The menu of a tab is asked for: at a point, or below the tab. False when it has none.
    fn ask_menu(&mut self, cx: &mut EventCx<'_>, i: usize, at: Option<(i32, i32)>) -> bool {
        if !self.items.get(i).is_some_and(|t| t.enabled) {
            return false;
        }
        self.put(cx, None);
        self.choose(cx, i);
        let below = || self.spots(cx.env, cx.rect).get(i).map_or((cx.rect[0], cx.rect[1]), |s| (s.rect[0].max(cx.rect[0]), s.rect[3].min(cx.rect[3])));
        let (x, y) = at.unwrap_or_else(below);
        // for the app a place is where it is on the screen
        let x = if cx.env.is_rtl() { cx.window.0 - 1 - x } else { x };
        cx.emit(Action::Menu { item: Some(i), x, y });
        true
    }

    fn choose(&mut self, cx: &mut EventCx<'_>, i: usize) {
        if Some(i) != self.chosen() && self.items.get(i).is_some_and(|t| t.enabled) {
            (self.selected, self.none, self.keyboard) = (i, false, None);
            cx.emit(Action::Select(i));
            // the panel changes too
            cx.redraw();
            cx.relayout();
        }
    }
}

impl Widget for Tabs {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let head = self.height(cx.env) + if self.panels.is_empty() && !self.area { 0 } else { Tabs::apart(cx.env) };
        let strip: i32 = self.items.iter().map(|t| self.natural(cx.env, t).0).sum();
        let (mut w, mut h) = (strip, 0);
        let frame = self.inside(cx.env, [0; 4]);
        let around = (frame[0] - frame[2], frame[1] - frame[3]);
        for k in cx.children() {
            let c = cx.child(k, ((max.0 - around.0).max(0), (max.1 - head - around.1).max(0)));
            (w, h) = (w.max(c.0 + around.0), h.max(c.1 + around.1));
        }
        (w.min(max.0), head + h)
    }

    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        self.places.clear();
        self.spots(cx.env, r);
        let top = (self.strip(cx.env, r)[3] + Tabs::apart(cx.env)).min(r[3]);
        for child in cx.children() {
            let shown = self.panels.iter().position(|p| *p == child).is_none_or(|i| Some(i) == self.chosen());
            cx.place(child, if shown { self.inside(cx.env, [r[0], top, r[2], r[3]]) } else { [0; 4] });
        }
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let r = cx.rect;
        let still = cx.state.at_rest();
        let strip = self.strip(cx.env, self.within(r));
        let layout = cx.env.style.tabs();
        let (segments, marks, role) = (self.segments(cx.env), self.marks(cx.env), self.text(cx.env));
        // the mark goes from one tab to the other, and is not of the tab
        let slides = marks && cx.env.style.slides(Mark::RibbonTab);
        if !self.panels.is_empty() || self.area {
            // an attached tab covers the top line of the panel
            let over = if layout == TabLayout::Attached { cx.env.stroke(1) } else { 0 };
            let top = (strip[3] - over + Tabs::apart(cx.env)).min(r[3]);
            cx.common(Common::TabPanel, [r[0], top, r[2], r[3]], still);
        }
        let spots = self.spots(cx.env, r);
        let mut on_way = None;
        if layout == TabLayout::Segmented {
            if let (Some(a), Some(b)) = (spots.first().map(|s| s.rect), spots.last().map(|s| s.rect)) {
                cx.common(Common::SegmentTrack, [a[0], a[1], b[2], b[3]], still);
            }
            on_way = self.paint_mark(cx, Mark::Segment, &spots);
        } else if !self.bare {
            // the strip stops above the line the selected tab covers
            cx.common(Common::TabStrip, strip, still);
        }
        let n = spots.len();
        for (i, (t, &Spot { rect: q, label })) in self.items.iter().zip(&*spots).enumerate() {
            if !painted(cx, q) {
                continue;
            }
            let place = Place::of(i, n);
            let opened = marks && self.opened == Some(i);
            let part = if opened { Common::MenuTitle } else if segments { Common::Segment(place) } else { Common::Tab(place) };
            let state = self
                .track
                .state(cx.state, still, i)
                .when(!t.enabled, State::DISABLED)
                .when(opened, State::OPEN)
                .when(Some(i) == self.chosen(), State::SELECTED)
                .when(self.chosen().is_some_and(|c| i == c + 1), State::AFTER_SELECTED)
                .when(i == self.marked() && cx.state.has(State::FOCUSED), State::FOCUSED)
                // a tab the keyboard is on and that is not chosen is lit too, for themes that mark the focus only on the chosen one
                .when(i == self.marked() && Some(i) != self.chosen() && cx.state.has(State::FOCUSED), State::HOT);
            let chosen = state.has(State::SELECTED);
            let state = if slides { state.without(State::SELECTED) } else { state };
            // the line between two segments does not show over the mark that goes by
            let over = on_way.is_some_and(|m| m[0] < q[0] && q[0] < m[2]);
            cx.common(part, q, state.when(over, State::AFTER_SELECTED));
            let inner = cx.env.content(Part::Common(part), q, state);
            // the chosen one stands out in the room that every one has for it
            let (role, label) = if marks {
                let role = if chosen { TextRole::Strong } else { role };
                (role, label.min(cx.env.width(role, &t.label)))
            } else {
                (role, label)
            };
            let icon = t.icon.map_or(0, |_| cx.size(Size::Icon));
            let gap = t.icon.map_or(0, |_| cx.size(Size::Gap));
            let mut x = mid(inner[0], inner[2], icon + gap + label).max(inner[0]);
            if let Some(mark) = t.icon {
                let color = cx.label(part, state);
                draw_icon(cx.target, mark, [x, inner[1], x + icon, inner[3]], icon, color, false);
                x += icon + gap;
            }
            // `inner` is already shifted by a pushed theme, so the text is not
            let color = t.color.filter(|_| t.enabled).unwrap_or_else(|| cx.label(part, state));
            cx.text(role, &t.label, [x, inner[1], inner[2].min(x + label), inner[3]], Align::Start, color);
        }
        // the mark of one with a colour of its own has it too
        let own = self.chosen().and_then(|i| self.items.get(i)).and_then(|t| t.color);
        if slides {
            cx.in_color(own, |cx| self.paint_ribbon_mark(cx, &spots));
        } else if !segments {
            cx.in_color(own, |cx| _ = self.paint_mark(cx, Mark::Tab, &spots));
        }
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        // keys, moves and presses that the panel did not use also arrive here
        let spots = self.spots(cx.env, cx.rect);
        let at = |x, y| spots.iter().position(|s| contains(s.rect, x, y));
        if let Some(pointer) = self.track.follow(cx, event, at, |i| spots.get(i).map_or([0; 4], |s| s.rect)) {
            return match pointer {
                Pointer::Down(i) => {
                    let again = self.editable && matches!(event, Event::Down { count: 2, .. }) && Some(i) == self.chosen() && self.items[i].enabled;
                    self.choose(cx, i);
                    if again {
                        cx.emit(Action::DoubleClick(i));
                    }
                    true
                }
                Pointer::Pass => false,
                _ => true,
            };
        }
        let n = self.items.len();
        let can = |i: usize| self.items[i].enabled;
        let from = Some(self.marked());
        let to = match event {
            Event::Focus(on) => {
                self.focused = on;
                if !on {
                    // it comes back to the chosen one
                    self.keyboard = None;
                }
                return true;
            }
            Event::Item(i) => {
                self.choose(cx, i);
                return true;
            }
            Event::Down { x, y, button: Button::Secondary, .. } if self.editable => return at(x, y).is_some_and(|i| self.ask_menu(cx, i, Some((x, y)))),
            Event::Key(Key::Function(10), m) if self.editable && self.focused && m.shift && !(m.ctrl || m.alt || m.meta) => return self.ask_menu(cx, self.marked(), None),
            Event::Access(Some(i), AccessAction::Expand) if self.editable => return self.ask_menu(cx, i, None),
            // the tab with the focus is the selected one, unless it waits
            Event::Access(Some(i), AccessAction::Focus) if i < n && can(i) => Some(i),
            Event::Key(Key::Enter | Key::Space, m) if self.focused && !(m.ctrl || m.alt || m.meta) && from != self.chosen() => {
                self.choose(cx, self.marked());
                return true;
            }
            Event::Key(key, m) if self.focused && !(m.ctrl || m.alt || m.meta) => match key_step(key, Key::Left, Key::Right, n, from, can) {
                None => return false,
                to => to,
            },
            Event::Text(c) if self.focused => {
                let items = &self.items;
                self.typed.find(cx.env.clock, c, from, n, |i| items[i].enabled.then(|| items[i].label.as_str()))
            }
            _ => return false,
        };
        if let Some(to) = to {
            self.go(cx, to);
        }
        true
    }

    fn focusable(&self) -> bool {
        true
    }

    fn repaints_items(&self) -> bool {
        true
    }

    fn clips(&self) -> bool {
        true
    }

    /// Some themes draw the panel as a card.
    fn card_under(&self, _: &Env, _: Rect, _: NodeId) -> bool {
        true
    }

    fn access(&self) -> Access {
        Access { active_item: (!self.items.is_empty()).then_some(self.marked()), vertical: Some(false), ..Access::new(Role::TabList, &self.name) }
    }

    fn access_items(&self, env: &mut Env, r: Rect) -> Vec<AccessItem> {
        let total = self.items.len() as u32;
        self.spots(env, r)
            .iter()
            .zip(&self.items)
            .enumerate()
            .map(|(index, (&Spot { rect, .. }, t))| {
                let mut access = Access::new(Role::Tab, &t.label);
                access.selected = Some(Some(index) == self.chosen());
                access.disabled = !t.enabled;
                access.popup = (self.editable && t.enabled).then_some(Popup::Menu);
                access.position = Some((index as u32 + 1, total));
                AccessItem { index, rect, depth: 0, access }
            })
            .collect()
    }
}
