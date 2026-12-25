// SPDX-License-Identifier: MPL-2.0

//! Side A of `native.rs`: the real controls of user32 and comctl32, only through their published
//! interface. Without a manifest and with the visual styles off they are the classic ones; with the
//! manifest of version 6 they are those of today.

#[cfg(windows)]
#[path = "native_common/mod.rs"]
mod common;

#[cfg(windows)]
mod controls {
    use std::cell::Cell;
    use std::ptr::null;

    use crate::common::sys::{self, DefWindowProcW, DeleteObject, DestroyWindow, Handle, Rect, SendMessageW, ShowWindow, module, wide};
    use crate::common::{self, Act, CITIES, COLUMNS, ROOTS, ROWS, Screen};

    #[repr(C)]
    struct ActCtx {
        size: u32,
        flags: u32,
        source: *const u16,
        arch: u16,
        language: u16,
        folder: *const u16,
        resource: *const u16,
        application: *const u16,
        module: Handle,
    }

    /// `COMBOBOXINFO`.
    #[repr(C)]
    #[derive(Default)]
    struct ComboInfo {
        size: u32,
        item: Rect,
        button: Rect,
        state: u32,
        combo: Handle,
        text: Handle,
        list: Handle,
    }

    #[repr(C)]
    struct Column {
        mask: u32,
        format: i32,
        width: i32,
        text: *const u16,
        max: i32,
        rest: [i32; 6],
    }

    #[repr(C)]
    struct Item {
        mask: u32,
        item: i32,
        sub: i32,
        state: u32,
        state_mask: u32,
        text: *const u16,
        max: i32,
        image: i32,
        param: isize,
        rest: [usize; 8],
    }

    #[repr(C)]
    struct Node {
        parent: Handle,
        after: Handle,
        mask: u32,
        item: Handle,
        state: u32,
        state_mask: u32,
        text: *const u16,
        max: i32,
        images: [i32; 2],
        children: i32,
        param: isize,
        rest: [usize; 8],
    }

    /// `WINDOWPOS`.
    #[repr(C)]
    struct Pos {
        hwnd: Handle,
        after: Handle,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        flags: u32,
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        fn SetFocus(hwnd: Handle) -> Handle;
        fn GetComboBoxInfo(hwnd: Handle, info: *mut ComboInfo) -> i32;
        fn SetWindowLongPtrW(hwnd: Handle, index: i32, value: isize) -> isize;
        fn CallWindowProcW(old: isize, hwnd: Handle, message: u32, w: usize, l: isize) -> isize;
        fn SystemParametersInfoW(what: u32, n: u32, value: *mut i32, flags: u32) -> i32;
        fn IsWindowVisible(hwnd: Handle) -> i32;
    }
    #[link(name = "gdi32")]
    unsafe extern "system" {
        fn CreateFontW(h: i32, w: i32, e: i32, o: i32, weight: i32, italic: u32, underline: u32, strike: u32, set: u32, out: u32, clip: u32, quality: u32, pitch: u32, face: *const u16) -> Handle;
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn CreateActCtxW(context: *const ActCtx) -> Handle;
        fn ActivateActCtx(context: Handle, cookie: *mut usize) -> i32;
        fn LoadLibraryW(name: *const u16) -> Handle;
        fn GetProcAddress(module: Handle, name: *const u8) -> Option<unsafe extern "system" fn() -> isize>;
    }

    thread_local! {
        static LIST: Cell<isize> = const { Cell::new(0) };
        /// Where a list that opens is sent: never on a screen.
        static PLACE: Cell<(i32, i32)> = const { Cell::new((0, 0)) };
    }

    /// The list of a combo box: the system would bring it to the nearest monitor.
    unsafe extern "system" fn list(hwnd: Handle, message: u32, w: usize, l: isize) -> isize {
        // SAFETY: `WM_WINDOWPOSCHANGING` brings a `WINDOWPOS`; the rest as it came.
        unsafe {
            let answer = CallWindowProcW(LIST.get(), hwnd, message, w, l);
            if message == 0x46 {
                let p = &mut *(l as *mut Pos);
                (p.x, p.y) = PLACE.get();
            }
            answer
        }
    }

    unsafe extern "system" fn procedure(hwnd: Handle, message: u32, w: usize, l: isize) -> isize {
        // SAFETY: the parameters as they came.
        unsafe { DefWindowProcW(hwnd, message, w, l) }
    }

    /// A line of what `native_ours layout` tells.
    struct Place {
        kind: String,
        rect: Rect,
        text: String,
    }

    pub struct Native {
        places: Vec<Place>,
        face: String,
        height: i32,
        smooth: bool,
        /// Of a row in a list, a tree and the list of a combo box.
        rows: [i32; 3],
        font: Handle,
        main: Handle,
        one: Handle,
        button: Handle,
        check: Handle,
        field: Handle,
        combo: Handle,
        drop: Handle,
        bar: Handle,
        screen: Screen,
        animated: bool,
    }

    const CHILD: u32 = 0x5000_0000;
    const TAB: u32 = 0x0001_0000;
    const SUNKEN: u32 = 0x200;

    fn send(hwnd: Handle, message: u32, w: usize, l: isize) -> isize {
        // SAFETY: a message to a window of ours, whose pointers live until it is back.
        unsafe { SendMessageW(hwnd, message, w, l) }
    }

    fn pointer(x: i32, y: i32) -> isize {
        ((y << 16) | (x & 0xFFFF)) as isize
    }

    fn size(hwnd: Handle) -> (i32, i32) {
        let mut r = [0; 4];
        // SAFETY: writes one rectangle.
        unsafe { sys::GetWindowRect(hwnd, &mut r) };
        (r[2] - r[0], r[3] - r[1])
    }

    impl Native {
        /// `classic` or `themed`, and the file with the places.
        pub fn new(styles: bool, layout: &str, manifest: Option<&str>) -> Native {
            // SAFETY: published functions, called as they are declared.
            unsafe {
                if styles {
                    let source = wide(manifest.expect("manifest=FILE"));
                    let context = CreateActCtxW(&ActCtx { size: size_of::<ActCtx>() as u32, flags: 0, source: source.as_ptr(), arch: 0, language: 0, folder: null(), resource: null(), application: null(), module: 0 });
                    assert_ne!(context, -1, "the manifest");
                    let mut cookie = 0;
                    assert_ne!(ActivateActCtx(context, &mut cookie), 0);
                } else {
                    // no part of a window is of the visual styles, not even a scroll bar
                    let theme = LoadLibraryW(wide("uxtheme.dll").as_ptr());
                    let set = GetProcAddress(theme, c"SetThemeAppProperties".as_ptr().cast()).expect("a published function");
                    std::mem::transmute::<unsafe extern "system" fn() -> isize, unsafe extern "system" fn(u32)>(set)(0);
                }
                let library = LoadLibraryW(wide("comctl32.dll").as_ptr());
                let start = GetProcAddress(library, c"InitCommonControlsEx".as_ptr().cast()).expect("a published function");
                // lists, trees, progress and the standard classes
                std::mem::transmute::<unsafe extern "system" fn() -> isize, unsafe extern "system" fn(*const [u32; 2]) -> i32>(start)(&[8, 0x4023]);
            }
            let text = std::fs::read_to_string(layout).expect("the places");
            let mut lines = text.lines().map(|l| l.split('\t').collect::<Vec<_>>());
            let look = lines.next().expect("the look");
            let places = lines.map(|l| Place { kind: l[0].into(), rect: [1, 2, 3, 4].map(|i| l[i].parse().expect("a number")), text: l[5].into() }).collect();
            let number = |i: usize| look[i].parse::<i32>().expect("a number");
            let mut animated = 0;
            // SAFETY: `SPI_GETCOMBOBOXANIMATION` writes one number.
            unsafe { SystemParametersInfoW(0x1004, 0, &mut animated, 0) };
            Native {
                places,
                face: look[1].into(),
                height: number(2),
                smooth: number(3) != 0,
                rows: [number(4), number(5), number(6)],
                font: 0,
                main: 0,
                one: 0,
                button: 0,
                check: 0,
                field: 0,
                combo: 0,
                drop: 0,
                bar: 0,
                screen: Screen::Form,
                animated: animated != 0,
            }
        }

        fn control(&self, class: &str, text: &str, extended: u32, style: u32, r: Rect) -> Handle {
            let (class, text) = (wide(class), wide(text));
            // SAFETY: a child of our window; the strings live until after the call.
            let hwnd = unsafe { sys::CreateWindowExW(extended, class.as_ptr(), text.as_ptr(), CHILD | style, r[0], r[1], r[2] - r[0], r[3] - r[1], self.main, 0, module(), null()) };
            assert_ne!(hwnd, 0, "a control");
            send(hwnd, 0x30, self.font as usize, 0);
            hwnd
        }

        fn form(&mut self) {
            let places = std::mem::take(&mut self.places);
            let first = |place: &mut Handle, hwnd: Handle| {
                if *place == 0 {
                    *place = hwnd;
                }
            };
            (self.button, self.check, self.field, self.combo, self.bar) = (0, 0, 0, 0, 0);
            let (mut checks, mut radios) = (0, 0);
            for p in &places {
                let r = p.rect;
                match p.kind.as_str() {
                    // BS_GROUPBOX
                    "group" => _ = self.control("BUTTON", &p.text, 0, 7, r),
                    "label" => _ = self.control("STATIC", &p.text, 0, 0, r),
                    // ES_AUTOHSCROLL
                    "field" => {
                        let field = self.control("EDIT", &p.text, SUNKEN, TAB | 0x80, r);
                        first(&mut self.field, field);
                    }
                    // BS_AUTOCHECKBOX
                    "check" => {
                        let check = self.control("BUTTON", &p.text, 0, TAB | 3, r);
                        send(check, 0xF1, usize::from(checks % 2 == 0), 0);
                        checks += 1;
                        first(&mut self.check, check);
                    }
                    // BS_AUTORADIOBUTTON, and WS_GROUP for the first of three
                    "radio" => {
                        let radio = self.control("BUTTON", &p.text, 0, 9 | if radios % 3 == 0 { 0x0002_0000 } else { 0 }, r);
                        send(radio, 0xF1, usize::from(radios == 0 || radios == 4), 0);
                        radios += 1;
                    }
                    "combo" => {
                        // CBS_DROPDOWNLIST | WS_VSCROLL; its height is with the list
                        let combo = self.control("COMBOBOX", "", 0, TAB | 0x0020_0003, [r[0], r[1], r[2], r[3] + 200]);
                        for city in CITIES {
                            send(combo, 0x143, 0, wide(city).as_ptr() as isize);
                        }
                        send(combo, 0x14E, p.text.parse().expect("a number"), 0);
                        // CB_SETITEMHEIGHT, of the list and of the box, whose border is outside it
                        send(combo, 0x153, 0, self.rows[2] as isize);
                        send(combo, 0x153, usize::MAX, (r[3] - r[1] - 6) as isize);
                        first(&mut self.combo, combo);
                    }
                    "progress" => {
                        let bar = self.control("msctls_progress32", "", 0, 0, r);
                        send(bar, 0x406, 0, 1000);
                        send(bar, 0x402, p.text.parse().expect("a number"), 0);
                        first(&mut self.bar, bar);
                    }
                    _ => {
                        let button = self.control("BUTTON", &p.text, 0, TAB, r);
                        first(&mut self.button, button);
                    }
                }
            }
            self.places = places;
            let mut info = ComboInfo { size: size_of::<ComboInfo>() as u32, ..ComboInfo::default() };
            let (x, y) = common::away();
            PLACE.set((x, y + common::FORM.1 + 50));
            // SAFETY: the list of a combo box of ours, whose procedure is called by ours.
            unsafe {
                GetComboBoxInfo(self.combo, &mut info);
                self.drop = info.list;
                // drawn although it is off every screen, as the window itself: WS_EX_LAYERED
                SetWindowLongPtrW(self.drop, -20, 0x0808_0088);
                sys::SetLayeredWindowAttributes(self.drop, 0, 0, 2);
                LIST.set(SetWindowLongPtrW(self.drop, -4, list as *const () as isize));
            }
        }

        fn list(&self, r: Rect) -> Handle {
            // LBS_NOTIFY | LBS_NOINTEGRALHEIGHT | WS_VSCROLL
            let list = self.control("LISTBOX", "", SUNKEN, TAB | 0x0020_0101, r);
            send(list, 0x1A0, 0, self.rows[0] as isize);
            for i in 0..ROWS {
                send(list, 0x180, 0, wide(&common::row(i)).as_ptr() as isize);
            }
            send(list, 0x186, 3, 0);
            list
        }

        fn table(&self, r: Rect) -> Handle {
            // LVS_REPORT | LVS_SINGLESEL | LVS_SHOWSELALWAYS
            let table = self.control("SysListView32", "", SUNKEN, TAB | 0x000D, r);
            // LVS_EX_FULLROWSELECT
            send(table, 0x1036, 0x20, 0x20);
            for (i, (name, width)) in COLUMNS.iter().enumerate() {
                let name = wide(name);
                let column = Column { mask: 6, format: 0, width: *width, text: name.as_ptr(), max: 0, rest: [0; 6] };
                send(table, 0x1061, i, &raw const column as isize);
            }
            // rows as high as ours: a list of small images that has none, whose height the rows follow
            // SAFETY: a published function of a library that is loaded.
            unsafe {
                let make = GetProcAddress(LoadLibraryW(wide("comctl32.dll").as_ptr()), c"ImageList_Create".as_ptr().cast()).expect("a published function");
                let make = std::mem::transmute::<unsafe extern "system" fn() -> isize, unsafe extern "system" fn(i32, i32, u32, i32, i32) -> Handle>(make);
                // LVM_SETIMAGELIST, LVSIL_SMALL
                send(table, 0x1003, 1, make(1, self.rows[0] - 1, 0, 1, 1));
            }
            // LVM_SETITEMCOUNT
            send(table, 0x102F, ROWS, 0);
            for i in 0..ROWS {
                for c in 0..COLUMNS.len() {
                    let text = wide(&common::cell(i, c));
                    let item = Item { mask: 1, item: i as i32, sub: c as i32, state: 0, state_mask: 0, text: text.as_ptr(), max: 0, image: 0, param: 0, rest: [0; 8] };
                    // LVM_INSERTITEMW, LVM_SETITEMTEXTW
                    if c == 0 { send(table, 0x104D, 0, &raw const item as isize) } else { send(table, 0x1074, i, &raw const item as isize) };
                }
            }
            let chosen = Item { mask: 0, item: 0, sub: 0, state: 3, state_mask: 3, text: null(), max: 0, image: 0, param: 0, rest: [0; 8] };
            send(table, 0x102B, 3, &raw const chosen as isize);
            let mut r = [0; 4];
            // LVM_GETITEMRECT
            send(table, 0x100E, 0, &raw mut r as isize);
            assert_eq!(r[3] - r[1], self.rows[0], "the height of a row of the table");
            table
        }

        fn tree(&self, r: Rect) -> Handle {
            // TVS_HASBUTTONS | TVS_LINESATROOT | TVS_SHOWSELALWAYS. Not TVS_HASLINES: ours has no dotted lines
            let tree = self.control("SysTreeView32", "", SUNKEN, TAB | 0x25, r);
            // TVM_SETITEMHEIGHT
            send(tree, 0x111B, self.rows[1] as usize, 0);
            let insert = |parent: Handle, i: usize, children: i32, open: bool| {
                let text = wide(&common::row(i));
                // TVIF_TEXT | TVIF_CHILDREN | TVIF_STATE, TVIS_EXPANDED; TVI_LAST
                let node = Node { parent, after: -0xFFFE, mask: 0x49, item: 0, state: if open { 0x20 } else { 0 }, state_mask: 0x20, text: text.as_ptr(), max: 0, images: [0; 2], children, param: 0, rest: [0; 8] };
                send(tree, 0x1132, 0, &raw const node as isize)
            };
            let children = ROWS / ROOTS;
            let mut chosen = 0;
            for root in 0..ROOTS {
                let parent = insert(-0x10000, root * children, 1, true);
                for i in 1..children {
                    let node = insert(parent, root * children + i, 0, false);
                    if root * children + i == 3 {
                        chosen = node;
                    }
                }
            }
            // TVM_SELECTITEM, TVGN_CARET
            send(tree, 0x110B, 9, chosen);
            // TVM_SETSCROLLTIME: a step at once, as in a list
            send(tree, 0x1121, 0, 0);
            tree
        }

        fn target(&self, act: Act) -> Handle {
            match act {
                Act::Press | Act::Release => self.button,
                Act::Toggle => self.check,
                Act::Type => self.field,
                Act::Progress => self.bar,
                Act::Open | Act::Show => self.drop,
                _ => if self.screen == Screen::Form { self.main } else { self.one },
            }
        }

        fn focus(hwnd: Handle) {
            // the focus of this thread, which is never the one in front
            // SAFETY: a window of ours.
            unsafe { SetFocus(hwnd) };
        }
    }

    impl common::Side for Native {
        fn open(&mut self, what: Screen) -> Handle {
            self.screen = what;
            // COLOR_BTNFACE + 1
            self.main = common::window("UuiBenchNative", procedure, what.size(), 16);
            let face = wide(&self.face);
            // SAFETY: a name that ends in zero. NONANTIALIASED_QUALITY or CLEARTYPE_QUALITY
            self.font = unsafe { CreateFontW(-self.height, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, if self.smooth { 5 } else { 3 }, 0, face.as_ptr()) };
            let (w, h) = what.size();
            match what {
                Screen::Form => self.form(),
                Screen::List => self.one = self.list([0, 0, w, h]),
                Screen::Table => self.one = self.table([0, 0, w, h]),
                Screen::Tree => self.one = self.tree([0, 0, w, h]),
            }
            // SAFETY: our window; `SW_SHOWNOACTIVATE`.
            unsafe { ShowWindow(self.main, 4) };
            if what != Screen::Form {
                Native::focus(self.one);
            }
            self.main
        }

        fn close(&mut self) {
            // SAFETY: ours.
            unsafe {
                DestroyWindow(self.main);
                DeleteObject(self.font);
            }
        }

        fn before(&mut self, act: Act, i: usize) {
            let at = pointer(8, 8);
            match act {
                Act::Press if i > 0 => _ = send(self.button, 0x202, 0, at),
                Act::Release => _ = send(self.button, 0x201, 1, at),
                Act::Type => {
                    Native::focus(self.field);
                    if i.is_multiple_of(12) {
                        send(self.field, 0x0C, 0, wide("Va").as_ptr() as isize);
                        send(self.field, 0xB1, 2, 2);
                    }
                }
                // CB_SHOWDROPDOWN
                Act::Open => _ = send(self.combo, 0x14F, 0, 0),
                Act::Show => {
                    // opened once by the combo box, which gives it its size
                    if i == 0 {
                        send(self.combo, 0x14F, 1, 0);
                        send(self.combo, 0x14F, 0, 0);
                    }
                    // SAFETY: our window; SW_HIDE.
                    unsafe { ShowWindow(self.drop, 0) };
                }
                _ => {}
            }
        }

        fn act(&mut self, act: Act, i: usize) {
            let at = pointer(8, 8);
            match act {
                Act::Nothing => {}
                Act::Whole => unsafe {
                    // SAFETY: our window. RDW_INVALIDATE | RDW_ERASE | RDW_FRAME | RDW_ALLCHILDREN
                    sys::RedrawWindow(self.main, null(), 0, 0x485);
                },
                Act::Press => _ = send(self.button, 0x201, 1, at),
                Act::Release => _ = send(self.button, 0x202, 0, at),
                Act::Toggle => {
                    send(self.check, 0x201, 1, at);
                    send(self.check, 0x202, 0, at);
                }
                Act::Type => _ = send(self.field, 0x102, usize::from(b'a' + (i % 26) as u8), 1),
                Act::Progress => _ = send(self.bar, 0x402, if i.is_multiple_of(2) { 700 } else { 300 }, 0),
                Act::Open => {
                    send(self.combo, 0x201, 1, at);
                    send(self.combo, 0x202, 0, at);
                    // SAFETY: only asks, and paints what waits in it.
                    unsafe {
                        assert_ne!(IsWindowVisible(self.drop), 0, "the list did not open");
                        sys::RedrawWindow(self.drop, null(), 0, 0x180);
                    }
                }
                // SW_SHOWNOACTIVATE
                Act::Show => unsafe {
                    // SAFETY: our window.
                    ShowWindow(self.drop, 4);
                    sys::RedrawWindow(self.drop, null(), 0, 0x180);
                },
                // the list box answers the wheel with a timer, and slides: LB_GETTOPINDEX, LB_SETTOPINDEX
                Act::Wheel if self.screen == Screen::List => {
                    let top = send(self.one, 0x18E, 0, 0);
                    send(self.one, 0x197, (if i % 40 < 20 { top + 3 } else { top - 3 }).max(0) as usize, 0);
                }
                Act::Wheel => {
                    let (x, y) = common::away();
                    let turn: i32 = if i % 40 < 20 { -120 } else { 120 };
                    send(self.one, 0x20A, (turn as usize & 0xFFFF) << 16, pointer(x + 100, y + 200));
                }
            }
        }

        fn popup(&self) -> Option<Handle> {
            // SAFETY: only asks.
            (self.screen == Screen::Form && unsafe { IsWindowVisible(self.drop) } != 0).then_some(self.drop)
        }

        fn print(&mut self, act: Act, dc: Handle) {
            // WM_PRINT with PRF_NONCLIENT | PRF_CLIENT | PRF_ERASEBKGND | PRF_CHILDREN
            send(self.target(act), 0x317, dc as usize, 0x1E);
        }

        fn part(&mut self, act: Act) -> (i32, i32) {
            if act == Act::Open {
                self.act(act, 0);
            }
            size(self.target(act))
        }
    }

    /// `classic|themed layout=FILE [manifest=FILE] [pictures=FOLDER] WAY...`
    pub fn main() {
        common::settle();
        let args: Vec<String> = std::env::args().skip(1).collect();
        let after = |name: &str| args.iter().find_map(|a| a.strip_prefix(name));
        let mut native = Native::new(args[0] == "themed", after("layout=").expect("layout=FILE"), after("manifest="));
        let ways: Vec<&str> = args.iter().map(String::as_str).filter(|a| ["window", "fence", "memory", "start"].contains(a)).collect();
        if after("pictures=").is_some() {
            println!("note\tthe system slides the list of a combo box: {}", native.animated);
        }
        common::main(&mut native, &ways, after("pictures="));
    }

}

#[cfg(windows)]
fn main() {
    controls::main();
}

#[cfg(not(windows))]
fn main() {}
