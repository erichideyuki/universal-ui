// SPDX-License-Identifier: MPL-2.0

//! A real window, out of every screen and never active: what it answers to the system, and what comes of the mouse and
//! the keys. In one test, for the windows are of one thread.

#![cfg(windows)]

use std::cell::RefCell;
use std::rc::Rc;

use uui_controls::Button;
use uui_core::{Action, Env, Flex, Ui};
use uui_inputs::TextField;
use uui_navigation::WindowFrame;
use uui_overlays::{MenuButton, MenuEntry};
use uui_platform_win9x::{Options, Window, pump};
use uui_text_gdi::Gdi;
use uui_theme_era::Classic;

#[link(name = "user32")]
unsafe extern "system" {
    fn SendMessageA(hwnd: isize, message: u32, w: usize, l: isize) -> isize;
    fn SetWindowPos(hwnd: isize, after: isize, x: i32, y: i32, w: i32, h: i32, flags: u32) -> i32;
    fn GetWindowRect(hwnd: isize, r: *mut [i32; 4]) -> i32;
    fn IsWindow(hwnd: isize) -> i32;
    fn GetForegroundWindow() -> isize;
    fn GetWindowRgn(hwnd: isize, region: isize) -> i32;
}

#[link(name = "gdi32")]
unsafe extern "system" {
    fn CreateRectRgn(x0: i32, y0: i32, x1: i32, y1: i32) -> isize;
    fn DeleteObject(o: isize) -> i32;
}

/// The window of a menu that grows as it opens has room for all of it and for its shadow, and is not cut.
fn a_round_menu_is_whole() {
    let style = || Box::new(uui_theme_material::Material::dense(uui_theme_material::Seed::ALL[0], false));
    let mut ui = Ui::new(Env::new(style(), style(), Box::<Gdi>::default()), Flex::row());
    let root = ui.root();
    ui.add(root, MenuButton::new("Start", (1..9).map(|i| MenuEntry::new(i, "An entry of it")).collect()));
    let options = Options { place: Some([0, 0, 500, 48]), bar: true, outside: true, hidden: true, ..Options::default() };
    let window = Window::open(&options, ui, None, Box::new(|_, _| {})).unwrap();
    pump();
    for (m, w) in [(0x200, 0), (0x201, 1), (0x202, 0)] {
        unsafe { SendMessageA(window.handle(), m, w, at(20, 24)) };
    }
    let menu = window.popups()[0];
    let (mut whole, mut body) = ([0; 4], [0; 4]);
    unsafe {
        GetWindowRect(menu, &mut whole);
        let region = CreateRectRgn(0, 0, 0, 0);
        assert_eq!(GetWindowRgn(menu, region), 0);
        DeleteObject(region);
    }
    window.update(|ui| body = ui.popups()[0].body);
    assert!(body[3] - body[1] > 200, "{body:?}");
    assert!(whole[2] - whole[0] > body[2] - body[0] && whole[3] - whole[1] > body[3] - body[1], "{whole:?} around {body:?}");
    window.close();
    pump();
}

fn at(x: i32, y: i32) -> isize {
    (y as isize) << 16 | (x as isize & 0xFFFF)
}

/// A bar of 28 pixels, whose menu is higher than it: it opens in a window of its own, and one of an entry in another.
fn a_menu_goes_out_of_its_window() {
    let told = Rc::new(RefCell::new(Vec::new()));
    let mut ui = Ui::new(Env::new(Box::new(Classic::w9x()), Box::new(Classic::w9x()), Box::<Gdi>::default()), Flex::row());
    let root = ui.root();
    let more = MenuEntry::new(0, "More").submenu(vec![MenuEntry::new(3, "Third"), MenuEntry::new(4, "Fourth")]);
    let button = ui.add(root, MenuButton::new("Start", vec![MenuEntry::new(1, "First"), MenuEntry::new(2, "Second"), more]));
    let log = told.clone();
    let options = Options { place: Some([0, 0, 500, 28]), bar: true, outside: true, hidden: true, ..Options::default() };
    let window = Window::open(&options, ui, None, Box::new(move |_, e| log.borrow_mut().push(e.action))).unwrap();
    let send = |hwnd: isize, message: u32, w: usize, l: isize| unsafe { SendMessageA(hwnd, message, w, l) };
    let place = |hwnd: isize| {
        let mut r = [0; 4];
        assert_ne!(unsafe { GetWindowRect(hwnd, &mut r) }, 0);
        r
    };
    let click = |hwnd: isize, x: i32, y: i32| {
        send(hwnd, 0x200, 0, at(x, y));
        send(hwnd, 0x201, 1, at(x, y));
        send(hwnd, 0x202, 0, at(x, y));
        pump();
    };
    assert_eq!(send(window.handle(), 0x21, 0, 0), 3); // it does not take the keyboard
    let b = window.update(|ui| ui.rect(button)).unwrap();
    click(window.handle(), (b[0] + b[2]) / 2, 14);
    let menu = window.popups();
    assert_eq!(menu.len(), 1);
    let (m, w) = (place(menu[0]), place(window.handle()));
    assert!(m[1] >= w[1] + b[3] - 1 && m[3] - m[1] > 40, "{m:?} under {w:?}");
    // the last entry opens another one beside it
    click(menu[0], 20, m[3] - m[1] - 12);
    let both = window.popups();
    assert_eq!(both.len(), 2);
    let sub = place(both[1]);
    assert!(sub[0] >= m[2] - 8, "{sub:?} beside {m:?}");
    click(both[1], 20, 12);
    assert_eq!(told.borrow().last(), Some(&Action::Command(3)));
    assert_eq!(window.popups(), []);
    assert_eq!(unsafe { IsWindow(menu[0]) }, 0);
    // and it closes when the window is not in use any more
    click(window.handle(), (b[0] + b[2]) / 2, 14);
    assert_eq!(window.popups().len(), 1);
    send(window.handle(), 0x06, 0, 0);
    pump();
    assert_eq!(window.popups(), []);
    window.close();
    pump();
    assert!(!window.is_open());
}

/// A menu that takes the place of another one is in a window that is there, every time that the pointer goes from one entry to the other.
fn a_menu_takes_the_place_of_another() {
    let mut ui = Ui::new(Env::new(Box::new(Classic::w9x()), Box::new(Classic::w9x()), Box::<Gdi>::default()), Flex::row());
    let root = ui.root();
    let inside = |name: &str| MenuEntry::new(0, name).submenu(vec![MenuEntry::new(3, "Third"), MenuEntry::new(4, "Fourth")]);
    ui.add(root, MenuButton::new("Start", vec![inside("Theme"), inside("Style")]));
    let options = Options { place: Some([0, 0, 500, 28]), bar: true, outside: true, hidden: true, ..Options::default() };
    let window = Window::open(&options, ui, None, Box::new(|_, _| {})).unwrap();
    pump();
    let send = |hwnd: isize, message: u32, w: usize, x: i32, y: i32| unsafe { SendMessageA(hwnd, message, w, at(x, y)) };
    for (m, w) in [(0x200, 0), (0x201, 1), (0x202, 0)] {
        send(window.handle(), m, w, 20, 14);
    }
    let menu = window.popups()[0];
    let mut last = [0; 4];
    for turn in 0..6 {
        // more to the left each time: it is not on its way to what is open
        send(menu, 0x200, 0, 60 - 5 * turn, if turn % 2 == 0 { 12 } else { 30 });
        pump();
        let all = window.popups();
        assert_eq!(all.len(), 2, "turn {turn}");
        let mut r = [0; 4];
        assert_ne!(unsafe { GetWindowRect(all[1], &mut r) }, 0, "turn {turn}: its window is gone");
        assert!(r[2] - r[0] > 20 && r != last, "turn {turn}: {r:?}");
        last = r;
    }
    window.close();
    pump();
}

/// A program with something that was not saved keeps its window.
fn a_window_may_stay() {
    let ui = Ui::new(Env::new(Box::new(Classic::w9x()), Box::new(Classic::w9x()), Box::<Gdi>::default()), Flex::row());
    let window = Window::open(&Options { hidden: true, ..Options::default() }, ui, None, Box::new(|_, _| {})).unwrap();
    let may = Rc::new(std::cell::Cell::new(false));
    let asked = may.clone();
    window.before_close(move || asked.get());
    window.close();
    pump();
    assert!(window.is_open());
    may.set(true);
    window.close();
    pump();
    assert!(!window.is_open());
}

/// The corners go with the theme, and not only with the size.
fn another_theme_has_other_corners() {
    let material = || Box::new(uui_theme_material::Material::dense(uui_theme_material::Seed::ALL[0], false));
    let mut ui = Ui::new(Env::new(material(), material(), Box::<Gdi>::default()), Flex::column());
    let root = ui.root();
    let frame = ui.add(root, WindowFrame::new("Test"));
    ui.set_grow(frame, 1);
    let window = Window::open(&Options { size: (300, 200), hidden: true, ..Options::default() }, ui, Some(frame), Box::new(|_, _| {})).unwrap();
    pump();
    // `COMPLEXREGION`, and none at all
    let shape = || unsafe {
        let region = CreateRectRgn(0, 0, 0, 0);
        let kind = GetWindowRgn(window.handle(), region);
        DeleteObject(region);
        kind
    };
    assert_eq!(shape(), 3);
    window.update(|ui| ui.set_styles(Box::new(Classic::w9x()), Box::new(Classic::w9x())));
    assert_eq!(shape(), 0);
    window.update(|ui| ui.set_styles(material(), material()));
    assert_eq!(shape(), 3);
    window.close();
    pump();
}

/// The message of the system, without asking it for a key, which would be taken from who uses the machine.
fn a_key_of_the_system_is_told() {
    let ui = Ui::new(Env::new(Box::new(Classic::w9x()), Box::new(Classic::w9x()), Box::<Gdi>::default()), Flex::row());
    let window = Window::open(&Options { hidden: true, ..Options::default() }, ui, None, Box::new(|_, _| {})).unwrap();
    let told = Rc::new(RefCell::new(Vec::new()));
    let (log, me) = (told.clone(), window.clone());
    window.hot_keys(&[], move |i| {
        // nothing of it is in use
        assert!(me.update(|_| {}).is_some());
        log.borrow_mut().push(i);
    });
    unsafe { SendMessageA(window.handle(), 0x312, 2, 0) };
    assert_eq!(*told.borrow(), [2]);
    window.close();
    pump();
}

#[test]
fn a_window_does_what_the_system_and_the_user_ask() {
    let told = Rc::new(RefCell::new(Vec::new()));
    let mut ui = Ui::new(Env::new(Box::new(Classic::w9x()), Box::new(Classic::w9x()), Box::<Gdi>::default()), Flex::column());
    let root = ui.root();
    let frame = ui.add(root, WindowFrame::new("Test"));
    ui.set_grow(frame, 1);
    let content = ui.add(frame, Flex::column().gap(8).pad(20));
    let button = ui.add(content, Button::new("Press").command(7));
    let field = ui.add(content, TextField::new("Name"));
    let log = told.clone();
    let options = Options { title: "Test", size: (400, 300), hidden: true, ..Options::default() };
    let window = Window::open(&options, ui, Some(frame), Box::new(move |_, e| log.borrow_mut().push(e.action))).unwrap();
    let hwnd = window.handle();
    let send = |message: u32, w: usize, l: isize| unsafe { SendMessageA(hwnd, message, w, l) };
    pump();
    assert_ne!(unsafe { GetForegroundWindow() }, hwnd);
    assert!(window.stats().paints > 0);
    assert_eq!(window.update(|ui| ui.rect(frame)), Some([0, 0, 400, 300]));

    // the parts of the frame, as the system asks for them
    let mut r = [0; 4];
    unsafe { GetWindowRect(hwnd, &mut r) };
    let hit = |x: i32, y: i32| send(0x84, 0, at(r[0] + x, r[1] + y));
    assert_eq!([hit(1, 150), hit(398, 150), hit(200, 1), hit(200, 298), hit(1, 1), hit(398, 298)], [10, 11, 12, 15, 13, 17]);
    assert_eq!([hit(150, 14), hit(200, 150)], [2, 1]);
    // the least size, and not over the taskbar
    let mut info = [[0i32; 2]; 5];
    send(0x24, 0, &raw mut info as isize);
    assert_eq!(info[3], [300, 200]);
    assert!(info[1][0] > 0);

    // a press on the button
    let middle = |r: [i32; 4]| ((r[0] + r[2]) / 2, (r[1] + r[3]) / 2);
    let click = |(x, y): (i32, i32)| {
        send(0x200, 0, at(x, y));
        send(0x201, 1, at(x, y));
        send(0x202, 0, at(x, y));
    };
    click(middle(window.update(|ui| ui.rect(button)).unwrap()));
    assert!(told.borrow().contains(&Action::Command(7)), "{:?}", told.borrow());

    // letters, with one of the code page, and a key that is no letter
    click(middle(window.update(|ui| ui.rect(field)).unwrap()));
    for c in [b'a', b'b', 0xE7] {
        send(0x102, c.into(), 0);
    }
    send(0x100, 0x25, 0);
    send(0x100, 0x08, 0);
    let text = window.update(|ui| ui.get::<TextField>(field).unwrap().value().to_string());
    assert_eq!(text.as_deref(), Some("aç"));

    // another size, and as an icon it stays as it was
    unsafe { SetWindowPos(hwnd, 0, 0, 0, 500, 350, 0x16) };
    assert_eq!(window.update(|ui| ui.rect(frame)), Some([0, 0, 500, 350]));
    send(0x05, 1, 0);
    assert_eq!(window.update(|ui| ui.rect(frame)), Some([0, 0, 500, 350]));

    // the handler has the tree: a change from inside it would find it in use
    assert_eq!(window.update(|_| window.update(|_| ())), Some(None));

    // the button of the frame closes it
    click((500 - 14, 14));
    pump();
    assert!(!window.is_open());
    assert_eq!(unsafe { IsWindow(hwnd) }, 0);
    assert_eq!(window.update(|_| ()), None);

    a_menu_goes_out_of_its_window();
    a_round_menu_is_whole();
    a_menu_takes_the_place_of_another();
    a_window_may_stay();
    another_theme_has_other_corners();
    a_key_of_the_system_is_told();
}
