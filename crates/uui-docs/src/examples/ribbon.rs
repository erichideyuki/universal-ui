// SPDX-License-Identifier: MPL-2.0

use std::rc::Rc;

use uui_controls::{Button, Icon, Label};
use uui_core::shape::inset;
use uui_core::{Access, Action, Align, ButtonKind, ColorRole, Event, EventCx, Extent, Face, Flex, Key, Measure, NodeId, Paint, Rect, Rgb, Role, TextRole, Ui, UiEvent, Widget};
use uui_lists::{List, ListItem};
use uui_navigation::{NavItem, SideBar, WindowFrame};
use uui_overlays::{ItemPainter, ItemPlace, MenuEntry, PaintedItem};
use uui_ribbon::{Arrangement, Choice, Cover, Opens, OverBars, Ribbon, RibbonGroup, RibbonTab, Tool, ToolKind};

use crate::drawings as d;

const SERIF: &str = "Georgia,Times New Roman,serif";
const SANS: &str = "Segoe UI,Helvetica,Arial,sans-serif";
const MONO: &str = "Consolas,Courier New,monospace";

/// A style of the letter: name, faces, size, weight, italic, colour.
type TextLook = (&'static str, &'static str, i32, u16, bool, Option<Rgb>);
const STYLES: [TextLook; 10] = [
    ("Normal", SERIF, 15, 400, false, None),
    ("Title", SERIF, 25, 700, false, None),
    ("Subtitle", SERIF, 17, 400, false, Some(0x5E_6A7D)),
    ("Heading 1", SANS, 20, 600, false, Some(0x1F_5FAF)),
    ("Heading 2", SANS, 17, 600, false, Some(0x1F_5FAF)),
    ("Quote", SERIF, 16, 400, true, None),
    ("Strong", SERIF, 15, 700, false, None),
    ("Emphasis", SERIF, 15, 400, true, Some(0xB3_541E)),
    ("Code", MONO, 14, 400, false, None),
    ("Caption", SANS, 12, 400, false, Some(0x55_5555)),
];
const FONTS: [&str; 12] = ["Georgia", "Segoe UI", "Arial", "Cambria", "Comic Sans MS", "Consolas", "Courier New", "Impact", "Palatino Linotype", "Times New Roman", "Trebuchet MS", "Verdana"];
const SIZES: [&str; 6] = ["10", "12", "14", "18", "24", "32"];
const INKS: [(&str, Rgb); 5] = [("Black", 0x1B_1B1B), ("Red", 0xC0_392B), ("Blue", 0x1F_5FAF), ("Green", 0x2E_7D32), ("Purple", 0x67_50A4)];
const MARKERS: [(&str, Rgb); 3] = [("Yellow", 0xFF_E066), ("Green", 0xB8_E8B0), ("Blue", 0xBB_DDFB)];

// The commands that the letter answers; the others are only told.
const FONT: u32 = 1;
const SIZE: u32 = 2;
const LARGER: u32 = 3;
const SMALLER: u32 = 4;
const BOLD: u32 = 5;
const ITALIC: u32 = 6;
const INK: u32 = 9;
const MARKER: u32 = 10;
const ALIGN: u32 = 20; // start, centre and end
const STYLE: u32 = 30;
const CLEAR: u32 = 31;
const OPEN: u32 = 40;
const TABLE: u32 = 1000; // and the rows times ten, and the columns

/// The ribbon does not know what a font is: it asks for each row.
struct Fonts;

impl ItemPainter for Fonts {
    fn paint(&self, cx: &mut Paint<'_>, item: &PaintedItem<'_>) -> bool {
        // the closed box is written by the theme
        if item.place == ItemPlace::Box {
            return false;
        }
        cx.face_text(&Face { faces: item.name, size: 14, weight: 400, italic: false }, item.name, item.rect, Align::Start, item.color);
        true
    }
}

struct Styles;

impl ItemPainter for Styles {
    fn paint(&self, cx: &mut Paint<'_>, item: &PaintedItem<'_>) -> bool {
        let (name, faces, size, weight, italic, color) = STYLES[item.index];
        let (text, most, align) = match item.place {
            ItemPlace::Box => return false,
            ItemPlace::Row => (name, 20, Align::Start),
            ItemPlace::Tile => ("AaBb", 17, Align::Centre),
        };
        // on a strong mark the colour of the theme wins
        let color = color.filter(|_| !item.strong).unwrap_or(item.color);
        cx.face_text(&Face { faces, size: size.min(most), weight, italic }, text, item.rect, align, color);
        true
    }
}

/// The whole content of what a tool opens may be a component of the app.
#[derive(Default)]
struct TableSize {
    columns: i32,
    rows: i32,
}

impl TableSize {
    const CELL: i32 = 18;

    fn text(&self) -> String {
        format!("{} × {} table", self.columns, self.rows)
    }

    fn head(cx: &uui_core::Env) -> i32 {
        cx.line(TextRole::Body) + cx.px(4)
    }

    fn set(&mut self, cx: &mut EventCx<'_>, columns: i32, rows: i32) {
        (self.columns, self.rows) = (columns.clamp(1, 8), rows.clamp(1, 6));
        cx.redraw();
    }
}

impl Widget for TableSize {
    fn measure(&self, cx: &mut Measure<'_>, _: Extent) -> Extent {
        (8 * cx.px(Self::CELL), Self::head(cx.env) + 6 * cx.px(Self::CELL))
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let [x, y, x1, _] = cx.rect;
        let (head, cell) = (Self::head(cx.env), cx.px(Self::CELL));
        let color = cx.color(ColorRole::Text);
        cx.text(TextRole::Body, &self.text(), [x, y, x1, y + head], Align::Start, color);
        for i in 0..48 {
            let (c, r) = (i % 8, i / 8);
            let q = [x + c * cell, y + head + r * cell, x + (c + 1) * cell, y + head + (r + 1) * cell];
            let (line, face) = (cx.color(ColorRole::TextDim), cx.color(if c < self.columns && r < self.rows { ColorRole::Accent } else { ColorRole::View }));
            cx.target.fill(inset(q, cx.px(1)), line);
            cx.target.fill(inset(q, cx.px(1) + cx.env.stroke(1)), face);
        }
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let at = |cx: &EventCx<'_>, x: i32, y: i32| {
            let cell = cx.px(Self::CELL);
            ((x - cx.rect[0]) / cell + 1, (y - cx.rect[1] - Self::head(cx.env)) / cell + 1)
        };
        match event {
            Event::Move { x, y } | Event::Down { x, y, .. } => {
                let (c, r) = at(cx, x, y);
                self.set(cx, c, r);
            }
            Event::Up { inside: true, .. } | Event::Item(_) | Event::Key(Key::Enter | Key::Space, _) => cx.emit(Action::Command(TABLE + (self.rows * 10 + self.columns) as u32)),
            Event::Key(Key::Left, _) => self.set(cx, self.columns - 1, self.rows),
            Event::Key(Key::Right, _) => self.set(cx, self.columns + 1, self.rows),
            Event::Key(Key::Up, _) => self.set(cx, self.columns, self.rows - 1),
            Event::Key(Key::Down, _) => self.set(cx, self.columns, self.rows + 1),
            _ => return false,
        }
        true
    }

    fn focusable(&self) -> bool {
        true
    }

    fn access(&self) -> Access {
        Access::new(Role::Button, &self.text())
    }
}

/// The letter: its second paragraph has what the commands say.
#[derive(Clone, Default)]
struct Letter {
    style: usize,
    font: Option<usize>,
    size: Option<i32>,
    bold: bool,
    italic: bool,
    ink: Option<Rgb>,
    marker: Option<Rgb>,
    align: u32,
}

const TEXT: &str = "This paragraph takes what you choose, in the ribbon or in a toolbar: the command and its state are the same in both, and only the place where they are changes.";

impl Letter {
    fn face(&self) -> Face<'static> {
        let (_, faces, size, weight, italic, _) = STYLES[self.style];
        Face { faces: self.font.map_or(faces, |f| FONTS[f]), size: self.size.unwrap_or(size), weight: if self.bold { 700 } else { weight }, italic: italic || self.italic }
    }

    /// The lines of the paragraph in this width.
    fn lines(&self, env: &mut uui_core::Env, width: i32) -> Vec<String> {
        let mut lines = vec![String::new()];
        for word in TEXT.split(' ') {
            let line = lines.last().unwrap();
            let longer = if line.is_empty() { word.to_owned() } else { format!("{line} {word}") };
            if !line.is_empty() && env.face_width(&self.face(), &longer) > width {
                lines.push(word.to_owned());
            } else {
                *lines.last_mut().unwrap() = longer;
            }
        }
        lines
    }
}

impl Widget for Letter {
    fn measure(&self, _: &mut Measure<'_>, max: Extent) -> Extent {
        max
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let r = cx.rect;
        let desk = cx.color(ColorRole::Backdrop);
        cx.target.fill(r, desk);
        let width = (r[2] - r[0] - cx.px(32)).min(cx.px(600)).max(0);
        let x = r[0] + (r[2] - r[0] - width) / 2;
        let page: Rect = [x, r[1] + cx.px(16), x + width, r[3]];
        let line = cx.color(ColorRole::Line);
        cx.target.fill(page, line);
        cx.target.fill([page[0] + 1, page[1] + 1, page[2] - 1, page[3]], 0xFF_FFFF);
        let (left, right, mut y) = (page[0] + cx.px(32), page[2] - cx.px(32), page[1] + cx.px(20));
        let mut write = |cx: &mut Paint<'_>, face: &Face<'_>, text: &str, high: i32, align: Align, color: Rgb, marker: Option<Rgb>| {
            let q = [left, y, right, y + cx.px(high)];
            if let Some(marker) = marker {
                let wide = cx.env.face_width(face, text).min(q[2] - q[0]);
                let at = match align {
                    Align::Start | Align::Stretch => q[0],
                    Align::Centre => (q[0] + q[2] - wide) / 2,
                    Align::End => q[2] - wide,
                };
                cx.target.fill([at, q[1], at + wide, q[3]], marker);
            }
            cx.face_text(face, text, q, align, color);
            y = q[3];
        };
        write(cx, &Face { faces: SERIF, size: 20, weight: 700, italic: false }, "A letter to nobody", 34, Align::Start, 0x1B_1B1B, None);
        write(cx, &Face { faces: SERIF, size: 15, weight: 400, italic: false }, "The text around it stays as it is.", 30, Align::Start, 0x1B_1B1B, None);
        let (face, ink) = (self.face(), self.ink.or(STYLES[self.style].5).unwrap_or(0x1B_1B1B));
        let align = [Align::Start, Align::Centre, Align::End][self.align as usize];
        for text in self.lines(cx.env, (right - left).max(1)) {
            write(cx, &face, &text, face.size * 3 / 2, align, ink, self.marker);
        }
    }

    fn access(&self) -> Access {
        Access::new(Role::Text, TEXT)
    }
}

fn button(command: u32, label: &str, icon: &'static uui_controls::Drawing) -> Tool {
    Tool::new(command, label, icon, ToolKind::Button)
}

fn menu(first: u32, names: &[&str]) -> Opens {
    Opens::Menu(names.iter().zip(first..).map(|(n, c)| MenuEntry::new(c, n)).collect())
}

fn home() -> RibbonTab {
    let style = Choice::new(&STYLES.map(|s| s.0)).chosen(0).width(104).painter(Rc::new(Styles), 28, 66)
        .action(MenuEntry::new(32, "New style from the text…").drawing(&d::STYLES))
        .action(MenuEntry::new(CLEAR, "Clear the format").drawing(&d::REJECT));
    let fonts = Choice::new(&FONTS).chosen(0).width(124).painter(Rc::new(Fonts), 24, 0).title(0, "Used in this letter").title(2, "The others");
    RibbonTab::groups("Home", vec![
        RibbonGroup::columns("clipboard", "Clipboard", &d::PASTE, vec![
            Tool::new(100, "Paste", &d::PASTE, ToolKind::Split(menu(101, &["Keep the format", "Text only", "As a picture"]))).large().shortcut("Ctrl+V"),
            button(104, "Cut", &d::CUT).medium().shortcut("Ctrl+X"),
            button(105, "Copy", &d::COPY).medium().shortcut("Ctrl+C"),
            button(106, "Copy format", &d::BRUSH).medium(),
        ]),
        RibbonGroup::rows("font", "Font", &d::FG, vec![
            vec![
                Tool::new(FONT, "Font", &d::STYLES, ToolKind::Box(fonts)),
                Tool::new(SIZE, "Size", &d::GROW, ToolKind::Box(Choice::new(&SIZES).chosen(2).width(52))),
                button(LARGER, "Larger", &d::GROW),
                button(SMALLER, "Smaller", &d::SHRINK),
            ],
            vec![
                Tool::new(BOLD, "Bold", &d::BOLD, ToolKind::Toggle).shortcut("Ctrl+B"),
                Tool::new(ITALIC, "Italic", &d::ITALIC, ToolKind::Toggle).shortcut("Ctrl+I"),
                Tool::separator(),
                Tool::new(INK, "Text colour", &d::FG, ToolKind::Split(Opens::List(Choice::colors(&INKS).chosen(1)))),
                Tool::new(MARKER, "Highlight", &d::HL, ToolKind::Split(Opens::List(Choice::colors(&MARKERS).chosen(0)))),
            ],
        ]).settings(110),
        RibbonGroup::rows("paragraph", "Paragraph", &d::LEFT, vec![
            vec![
                Tool::new(111, "Bullets", &d::BULLETS, ToolKind::Toggle),
                Tool::new(112, "Numbers", &d::NUMBERS, ToolKind::Toggle),
                Tool::separator(),
                button(113, "Less indent", &d::OUTDENT),
                button(114, "More indent", &d::INDENT),
            ],
            vec![
                Tool::new(ALIGN, "At the start", &d::LEFT, ToolKind::Radio(1)).on(true).shortcut("Ctrl+L"),
                Tool::new(ALIGN + 1, "In the middle", &d::CENTER, ToolKind::Radio(1)).shortcut("Ctrl+E"),
                Tool::new(ALIGN + 2, "At the end", &d::RIGHT, ToolKind::Radio(1)).shortcut("Ctrl+R"),
                Tool::separator(),
                Tool::new(115, "Line spacing", &d::SPACING, ToolKind::Drop(Opens::List(Choice::new(&["1.0", "1.15", "1.5", "2.0"]).chosen(2)))),
            ],
        ]).settings(116),
        RibbonGroup::columns("styles", "Styles", &d::STYLES, vec![Tool::new(STYLE, "Style", &d::STYLES, ToolKind::Gallery(style))]).settings(33),
        RibbonGroup::columns("editing", "Editing", &d::FIND, vec![
            button(120, "Find", &d::FIND).medium().shortcut("Ctrl+F"),
            button(121, "Replace", &d::REPLACE).medium().shortcut("Ctrl+H"),
            Tool::new(122, "Select", &d::SELECT, ToolKind::Drop(menu(123, &["All", "Same format"]))).medium(),
        ]),
    ])
}

fn insert() -> RibbonTab {
    let size: uui_ribbon::Own = Rc::new(|| Box::new(TableSize { columns: 3, rows: 2 }));
    RibbonTab::groups("Insert", vec![
        RibbonGroup::columns("tables", "Tables", &d::TABLE, vec![Tool::new(130, "Table", &d::TABLE, ToolKind::Drop(Opens::Own(size))).large()]),
        RibbonGroup::columns("pictures", "Pictures", &d::PICTURE, vec![
            button(131, "Picture", &d::PICTURE).large(),
            Tool::new(132, "Shapes", &d::SHAPES, ToolKind::Drop(menu(133, &["Line", "Rectangle", "Ellipse"]))).large(),
            button(136, "Chart", &d::CHART).large(),
        ]),
        RibbonGroup::columns("links", "Links", &d::LINK, vec![button(137, "Link", &d::LINK).medium().shortcut("Ctrl+K"), button(138, "Bookmark", &d::BOOKMARK).medium(), button(150, "Comment", &d::COMMENT).medium()]),
    ])
}

fn review() -> RibbonTab {
    RibbonTab::groups("Review", vec![
        RibbonGroup::columns("proofing", "Proofing", &d::SPELL, vec![button(140, "Spelling", &d::SPELL).large().shortcut("F7"), button(141, "Synonyms", &d::BOOK).medium(), button(142, "Count words", &d::COUNT).medium()]),
        RibbonGroup::columns("comments", "Comments", &d::COMMENT, vec![button(150, "Comment", &d::COMMENT).large(), button(151, "Delete", &d::UNCOMMENT).medium(), button(152, "Previous", &d::PREV).medium(), button(153, "Next", &d::NEXT).medium()]),
    ])
}

fn view() -> RibbonTab {
    let kind = |command, label, icon| Tool::new(command, label, icon, ToolKind::Radio(2)).large();
    RibbonTab::groups("View", vec![
        RibbonGroup::columns("views", "Views", &d::PRINT, vec![kind(160, "Page", &d::PRINT).on(true), kind(161, "Reading", &d::BOOK), kind(162, "Web", &d::WEB)]),
        RibbonGroup::columns("show", "Show", &d::RULER, vec![
            Tool::new(163, "Ruler", &d::RULER, ToolKind::Check).on(true),
            Tool::new(164, "Grid lines", &d::GRID, ToolKind::Check),
            Tool::new(165, "Navigation", &d::PANE, ToolKind::Check),
        ]),
    ])
}

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    let window = ui.add(at, WindowFrame::new("Letter"));
    ui.set_grow(window, 1);
    // Over the toolbars File has a menu; without `with_menu` it opens its screen there too.
    let file = RibbonTab::screen("File", Cover::Window).over_bars(OverBars::Menu).with_menu(vec![
        MenuEntry::new(OPEN, "Open…").drawing(&d::FOLDER).shortcut("Ctrl+O"),
        MenuEntry::new(41, "Save").drawing(&d::SAVE).shortcut("Ctrl+S"),
    ]);
    let nodes = Ribbon::new("Letter", vec![file, home(), insert(), review(), view()])
        .tab_at_first(1)
        .arrangement(Arrangement::new().top(&["clipboard", "font", "styles"]).top(&["paragraph", "editing"]).start(&["pictures", "tables"]))
        .build(ui, window);
    let (ribbon, letter) = (nodes.ribbon, ui.add(nodes.content, Letter::default()));

    // Any content will do for a screen.
    let screen = ui.add(nodes.screen(0).unwrap(), Flex::row().align(Align::Stretch));
    let places = ui.add(screen, SideBar::new("File", vec![NavItem::new(Icon::Back, "Back"), NavItem::new(Icon::Info, "Information"), NavItem::new(Icon::Folder, "Open")]).expanded().selected(1));
    let side = ui.add(screen, Flex::column().gap(10).pad(20));
    ui.set_grow(side, 1);
    let title = ui.add(side, Label::new("Information").role(TextRole::Headline).heading());
    let about = ui.add(side, Label::new("One page, 43 words. Kept today, at 14:18."));
    let files = ui.add(side, List::new([ListItem::new("Letter"), ListItem::new("Report of November"), ListItem::new("Prices")]));
    let open = ui.add(side, Button::new("Open").kind(ButtonKind::Filled));
    let show = move |ui: &mut Ui, page: usize| {
        ui.get_mut::<Label>(title).unwrap().set_text(["", "Information", "Open"][page]);
        ui.set_visible(about, page == 1);
        [files, open].into_iter().for_each(|id| ui.set_visible(id, page == 2));
        ui.get_mut::<SideBar>(places).unwrap().set_selected(Some(page));
    };
    show(ui, 1);

    move |ui, event| {
        match event.action {
            Action::Select(0) if event.source == places => {
                show(ui, 1);
                Ribbon::back(ui, ribbon);
            }
            Action::Select(page) if event.source == places => show(ui, page),
            Action::Click if event.source == open => Ribbon::back(ui, ribbon),
            Action::Command(OPEN) => {
                show(ui, 2);
                Ribbon::visit(ui, ribbon, 0);
            }
            Action::Command(command) if nodes.is_from(event.source) => {
                let r = ui.get::<Ribbon>(ribbon).unwrap();
                let (chosen, on) = (r.chosen(command), r.is_on(command));
                let (size, ink, marker) = (r.chosen(SIZE).unwrap_or(2), r.chosen(INK), r.chosen(MARKER));
                let mut l = ui.get::<Letter>(letter).unwrap().clone();
                match command {
                    FONT => l.font = chosen,
                    SIZE => l.size = SIZES[size].parse().ok(),
                    LARGER | SMALLER => {
                        let size = if command == LARGER { (size + 1).min(5) } else { size.saturating_sub(1) };
                        Ribbon::set_chosen(ui, ribbon, SIZE, Some(size));
                        l.size = SIZES[size].parse().ok();
                    }
                    BOLD => l.bold = on,
                    ITALIC => l.italic = on,
                    INK => l.ink = ink.map(|i| INKS[i].1),
                    MARKER => l.marker = marker.map(|i| MARKERS[i].1),
                    STYLE => l = Letter { style: chosen.unwrap_or(0), align: l.align, ..Letter::default() },
                    CLEAR => {
                        l = Letter { align: l.align, ..Letter::default() };
                        Ribbon::set_chosen(ui, ribbon, STYLE, Some(0));
                        [BOLD, ITALIC].into_iter().for_each(|c| Ribbon::set_on(ui, ribbon, c, false));
                    }
                    _ if (ALIGN..ALIGN + 3).contains(&command) => l.align = command - ALIGN,
                    _ => return,
                }
                *ui.get_mut::<Letter>(letter).unwrap() = l;
            }
            _ => {}
        }
    }
}
