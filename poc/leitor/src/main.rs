// SPDX-License-Identifier: MPL-2.0

//! The documentation examples in a window of Windows, to be read by a screen
//! reader.
//!
//!   leitor.exe [EXAMPLE|all] [THEME] [/dark] [/msaa] [/test]
//!   leitor.exe /list
//!
//! Without an example, all of them that are not windows, in one page. `/msaa`
//! answers only with `IAccessible`. `/test` puts the window far from the
//! screen, without activating it, as if it had the keyboard, and writes its
//! handle. `/list` writes the names of the examples and of the themes. The
//! options may also start with `--`.

mod form;
mod win;

use std::cell::{OnceCell, RefCell};
use std::io::Write;
use std::ptr::null;
use std::rc::Rc;

use uui_core::{NodeId, Rect, Role, Scale, Ui};
use uui_docs::{Choice, EXAMPLES, Example, Stage, THEMES};
use uui_navigation::{Hit, WindowFrame};
use uui_platform_win32::{Content, Mode, Options, Surface};

use win::*;

const WM_DESTROY: u32 = 0x02;
const WM_SIZE: u32 = 0x05;
const WM_CLOSE: u32 = 0x10;
const WM_GETMINMAXINFO: u32 = 0x24;
const WM_NCCALCSIZE: u32 = 0x83;
const WM_NCHITTEST: u32 = 0x84;
const WM_NCACTIVATE: u32 = 0x86;

/// The examples, as the content of the window.
struct Page {
    stage: Stage,
    choice: Choice,
    /// What the window buttons asked.
    asked: Rc<RefCell<Vec<u32>>>,
}

impl Content for Page {
    fn ui(&mut self) -> &mut Ui {
        &mut self.stage.ui
    }

    fn pump(&mut self) {
        self.stage.pump();
        self.asked.borrow_mut().append(&mut self.stage.asked);
    }

    fn resize(&mut self, width: i32, height: i32) {
        self.stage.resize(width, height);
    }

    fn rescale(&mut self, scale: Scale) {
        if self.choice.scale != scale {
            self.choice.scale = scale;
            self.stage.restyle(&self.choice);
        }
    }
}

struct Window {
    surface: Surface,
    /// The frame of ours.
    frame: Option<NodeId>,
}

thread_local! {
    static WINDOW: OnceCell<Rc<Window>> = const { OnceCell::new() };
}

/// Does what the window buttons asked.
fn command(hwnd: Handle, asked: &RefCell<Vec<u32>>) {
    for command in asked.take() {
        // posted: the window would change in the middle of this
        // SAFETY: plain messages to our window.
        unsafe {
            match command {
                WindowFrame::CLOSE => PostMessageW(hwnd, WM_CLOSE, 0, 0),
                WindowFrame::MINIMIZE => PostMessageW(hwnd, 0x112, 0xF020, 0),
                WindowFrame::MAXIMIZE => PostMessageW(hwnd, 0x112, 0xF030, 0),
                WindowFrame::RESTORE => PostMessageW(hwnd, 0x112, 0xF120, 0),
                _ => 0,
            };
        }
    }
}

/// The part of the frame under a point of the window, as `WM_NCHITTEST`
/// answers it.
fn hit(ui: &mut Ui, id: NodeId, x: i32, y: i32) -> isize {
    let r = ui.rect(id);
    let Some(hit) = ui.get::<WindowFrame>(id).map(|f| f.hit_test(&ui.env, r, x, y)) else { return 1 };
    match hit {
        Hit::Caption => 2,
        Hit::Resize(h, v) => match (h, v) {
            (-1, 0) => 10,
            (1, 0) => 11,
            (0, -1) => 12,
            (-1, -1) => 13,
            (1, -1) => 14,
            (0, 1) => 15,
            (-1, 1) => 16,
            _ => 17,
        },
        // the window is dragged from where there is no control
        Hit::Unified => {
            let still = [Role::None, Role::Window, Role::Group, Role::Text, Role::Heading, Role::Navigation, Role::ToolBar, Role::MenuBar, Role::Status];
            let holds = |r: Rect| x >= r[0] && x < r[2] && y >= r[1] && y < r[3];
            let control = ui.access().iter().any(|n| holds(n.rect) && !still.contains(&n.access.role));
            if control { 1 } else { 2 }
        }
        _ => 1,
    }
}

impl Window {
    /// The messages of a window whose frame is ours; the rest is the surface's.
    fn message(&self, hwnd: Handle, message: u32, w: usize, l: isize) -> Option<isize> {
        match message {
            // SAFETY: ends our own loop.
            WM_DESTROY => unsafe { PostQuitMessage(0) },
            WM_SIZE => {
                // SAFETY: only asks.
                let maximized = unsafe { IsZoomed(hwnd) } != 0;
                self.surface.read(|c| {
                    if let Some(frame) = self.frame.and_then(|id| c.ui().get_mut::<WindowFrame>(id)) {
                        frame.set_maximized(maximized);
                    }
                });
            }
            WM_GETMINMAXINFO => {
                // without a frame of the system, a maximized window would cover
                // the task bar
                let mut work = [0i32; 4];
                // SAFETY: `SPI_GETWORKAREA` writes one rectangle, and the
                // message brings a `MINMAXINFO`, five points.
                unsafe {
                    SystemParametersInfoW(0x30, 0, work.as_mut_ptr().cast(), 0);
                    let info = &mut *(l as *mut [[i32; 2]; 5]);
                    info[1] = [work[2] - work[0], work[3] - work[1]];
                    info[2] = [work[0], work[1]];
                    info[3] = [320, 240];
                }
                return Some(0);
            }
            WM_NCHITTEST => {
                let mut p = [i32::from(l as i16), i32::from((l >> 16) as i16)];
                // SAFETY: changes one point.
                unsafe { ScreenToClient(hwnd, &mut p) };
                return Some(self.surface.read(|c| self.frame.map_or(1, |id| hit(c.ui(), id, p[0], p[1]))).unwrap_or(1));
            }
            _ => {}
        }
        self.surface.message(hwnd, message, w, l)
    }
}

unsafe extern "system" fn procedure(hwnd: Handle, message: u32, w: usize, l: isize) -> isize {
    // the client area is the whole window, from its creation on
    if message == WM_NCCALCSIZE {
        return 0;
    }
    // there is no title of the system to paint
    let l = if message == WM_NCACTIVATE { -1 } else { l };
    let window = WINDOW.with(|cell| cell.get().cloned()).filter(|x| x.surface.handle() == hwnd);
    let done = window.and_then(|x| x.message(hwnd, message, w, l));
    // SAFETY: the parameters of the message.
    done.unwrap_or_else(|| unsafe { DefWindowProcW(hwnd, message, w, l) })
}

/// Prints, when somebody reads: a program without a console may have no output.
fn say(text: &str) {
    let mut out = std::io::stdout();
    _ = writeln!(out, "{text}").and_then(|()| out.flush());
}

fn main() {
    // `--test` is `/test`, for the shells that take a slash for a path
    let args: Vec<String> = std::env::args().skip(1).map(|a| a.strip_prefix("--").map_or(a.clone(), |a| format!("/{a}"))).collect();
    let has = |name: &str| args.iter().any(|a| a.eq_ignore_ascii_case(name));
    if has("/list") {
        EXAMPLES.iter().chain([&form::FORM]).for_each(|e| say(&format!("example {}", e.id)));
        THEMES.iter().for_each(|t| say(&format!("theme {}", t.id)));
        return;
    }
    let mut examples: Vec<&Example> = EXAMPLES.iter().filter(|e| !e.desktop).collect();
    let mut name = "All";
    let mut style = THEMES.iter().position(|t| t.id == "winui").unwrap_or(0);
    for a in args.iter().filter(|a| !a.starts_with('/') && *a != "all") {
        if let Some(e) = EXAMPLES.iter().chain([&form::FORM]).find(|e| e.id == a) {
            (examples, name) = (vec![e], e.title);
        } else if let Some(i) = THEMES.iter().position(|t| t.id == a) {
            style = i;
        } else {
            say(&format!("no example and no theme is called {a}; /list tells them"));
            std::process::exit(2);
        }
    }
    let title = format!("Universal UI - {name}");
    let test = has("/test");
    uui_platform_win32::aware_of_dpi();

    // SAFETY: the class and the window of this thread; the strings live until
    // after the calls.
    unsafe {
        let instance = GetModuleHandleW(null());
        let class = wide("UniversalUi");
        RegisterClassW(&WndClassW {
            style: 0,
            procedure,
            class_extra: 0,
            window_extra: 0,
            instance,
            icon: 0,
            cursor: LoadCursorW(0, 32512),
            background: 0,
            menu: null(),
            name: class.as_ptr(),
        });
        // popup, with the system menu, the sizing border and both boxes: the
        // task bar and the title then act as in any window
        let window_style = 0x8000_0000 | 0x0008_0000 | 0x0004_0000 | 0x0002_0000 | 0x0001_0000;
        // in a test: never active, not in the task bar, out of the screen
        let (extended, at) = if test { (0x0800_0080, [-8000, -8000]) } else { (0, [60, 40]) };
        let hwnd = CreateWindowExW(extended, class.as_ptr(), wide(&title).as_ptr(), window_style, at[0], at[1], 640, 480, 0, 0, instance, null());
        if hwnd == 0 {
            say("no window");
            std::process::exit(1);
        }
        let dpi = uui_platform_win32::dpi(hwnd);
        let px = |v: i32| v * dpi as i32 / 96;
        let mut work = [0i32; 4];
        SystemParametersInfoW(0x30, 0, work.as_mut_ptr().cast(), 0);
        let largest = examples.iter().map(|e| e.size).fold((0, 0), |a, b| (a.0.max(b.0), a.1.max(b.1)));
        let size = [px(largest.0.max(760)).min(work[2] - work[0]), px(largest.1.max(620)).min(work[3] - work[1])];

        let choice = Choice { style, frame: style, dark: has("/dark"), scale: Scale::ratio(dpi, 96), ..Choice::default() };
        let mut stage = Stage::in_window(&examples, &title, &choice, Box::new(uui_text_gdi::Gdi::default()), size[0], size[1]);
        stage.ui.env.active = false;
        let frame = stage.window;
        let asked = Rc::new(RefCell::new(Vec::new()));
        let told = asked.clone();
        let options = Options { access: if has("/msaa") { Mode::Msaa } else { Mode::Auto }, quiet: test, told: Some(Rc::new(move || command(hwnd, &told))), ..Options::default() };
        let surface = Surface::attach(hwnd, Box::new(Page { stage, choice, asked }), options);
        WINDOW.with(|cell| _ = cell.set(Rc::new(Window { surface: surface.clone(), frame })));
        // SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE
        SetWindowPos(hwnd, 0, 0, 0, size[0], size[1], 0x16);
        ShowWindow(hwnd, if test { 4 } else { 1 });
        if test {
            surface.pretend_focus();
            say(&format!("window {hwnd}"));
        }
        InvalidateRect(hwnd, null(), 0);

        let mut m = Msg::default();
        while GetMessageW(&mut m, 0, 0, 0) > 0 {
            TranslateMessage(&m);
            DispatchMessageW(&m);
        }
    }
}
