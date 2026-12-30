// SPDX-License-Identifier: MPL-2.0

//! A program that draws by itself in a window of universal-ui (`docs/drawing.md`): a gauge, with a slider that changes it.
//!   cargo run -p uui-platform-win32 --example drawing
//!   cargo run -p uui-platform-win32 --example drawing -- FILE.png    the same in a window out of every screen: moves the
//!                                                                    slider by the keyboard and writes what is in the window

#[cfg(not(windows))]
fn main() {}

#[cfg(windows)]
fn main() {
    window::main();
}

#[cfg(windows)]
mod drawing {
    use uui_paint::{Brush, Cap, Color, FillRule, Filter, Glyph, GlyphSource, Join, Matrix, Painter, Path, Stop, Stroke};
    use uui_scene::{Image, ImageAlpha};
    use uui_surfaces::Draw;

    /// Shows a value from 0 to 100.
    pub struct Gauge {
        pub value: i32,
        /// 32 by 32.
        pub picture: Vec<u32>,
    }

    /// The size of the drawing, and the part of it that shows the value.
    pub const SIZE: (i32, i32) = (420, 260);
    pub const LIVE: [f64; 4] = [20.0, 10.0, 260.0, 190.0];

    /// The digits of a clock, as lines: a font made of outlines comes in by the same door.
    struct Digits;

    impl GlyphSource for Digits {
        fn units_per_em(&self, _: u32) -> f64 {
            10.0
        }

        fn outline(&self, _: u32, digit: u32, path: &mut Path) {
            const ON: [u8; 10] = [0x77, 0x24, 0x5D, 0x6D, 0x2E, 0x6B, 0x7B, 0x25, 0x7F, 0x6F];
            // top, left above, right above, middle, left below, right below, foot
            const AT: [[f64; 4]; 7] = [[1.0, 7.0, 4.0, 8.0], [0.0, 4.5, 1.0, 7.0], [4.0, 4.5, 5.0, 7.0], [1.0, 3.5, 4.0, 4.5], [0.0, 1.0, 1.0, 3.5], [4.0, 1.0, 5.0, 3.5], [1.0, 0.0, 4.0, 1.0]];
            for (_, r) in AT.iter().enumerate().filter(|(i, _)| ON[digit as usize % 10] >> i & 1 == 1) {
                path.round_rect(*r, 0.4);
            }
        }
    }

    impl Draw for Gauge {
        fn draw(&self, p: &mut Painter<'_>, (w, h): (f64, f64)) {
            let ink = Brush::Solid(Color::rgb(0x30_3A48));
            let stops = [Stop { at: 0.0, color: Color::rgb(0x2E_9E5B) }, Stop { at: 0.6, color: Color::rgb(0xF2_C230) }, Stop { at: 1.0, color: Color::rgb(0xD0_3A30) }];
            let mut path = Path::new();
            path.round_rect([0.5, 0.5, w - 0.5, h - 0.5], 14.0);
            p.fill(&path, &Brush::Linear { from: (0.0, 0.0), to: (0.0, h), stops: &[Stop { at: 0.0, color: Color::rgb(0xFF_FFFF) }, Stop { at: 1.0, color: Color::rgb(0xE8_EEF6) }] }, FillRule::NonZero);
            p.stroke(&path, &Brush::Solid(Color::rgb(0xB0_BCCC)), &Stroke::new(1.0));

            // the scale, and the needle
            let (x, y) = (140.0, 150.0);
            path.clear();
            path.move_to(x - 100.0, y).arc_to(100.0, 100.0, 0.0, false, true, x + 100.0, y);
            p.stroke(&path, &Brush::Linear { from: (x - 100.0, 0.0), to: (x + 100.0, 0.0), stops: &stops }, &Stroke { cap: Cap::Round, ..Stroke::new(18.0) });
            p.stroke(&path, &Brush::Solid(Color::rgba(0xFF_FFFF, 200)), &Stroke { dash: &[2.0, 100.0 * core::f64::consts::PI / 10.0 - 2.0], dash_offset: 1.0, ..Stroke::new(10.0) });
            p.save();
            p.transform(Matrix::rotate(f64::from(self.value) * 1.8 - 90.0).then(&Matrix::translate(x, y)));
            path.clear();
            path.move_to(-6.0, 0.0).line_to(0.0, -86.0).line_to(6.0, 0.0).close();
            p.stroke(&path, &ink, &Stroke { join: Join::Round, ..Stroke::new(3.0) });
            p.fill(&path, &ink, FillRule::NonZero);
            path.clear();
            path.ellipse([-12.0, -12.0, 12.0, 12.0]);
            p.fill(&path, &Brush::Radial { center: (-3.0, -3.0), radius: 14.0, stops: &[Stop { at: 0.0, color: Color::rgb(0x8E_9AAC) }, Stop { at: 1.0, color: Color::rgb(0x30_3A48) }] }, FillRule::NonZero);
            p.restore();
            let digits: Vec<Glyph> = self.value.to_string().bytes().enumerate().map(|(i, b)| Glyph { id: u32::from(b - b'0'), x: 120.0 + i as f64 * 15.0, y: 186.0 }).collect();
            p.glyphs(&Digits, 0, 22.0, &ink, &digits);

            // a picture, as it is, larger and turned, in a clip by a path; and two things with one opacity
            let image = Image { width: 32, height: 32, stride: 32, alpha: ImageAlpha::Opaque, pixels: &self.picture };
            let all = [0.0, 0.0, 32.0, 32.0];
            p.image(&image, all, [280.0, 20.0, 312.0, 52.0], Filter::Smooth);
            p.save();
            path.clear();
            path.ellipse([325.0, 15.0, 405.0, 95.0]);
            p.clip_path(&path, FillRule::NonZero);
            p.transform(Matrix::rotate(20.0).then(&Matrix::translate(365.0, 55.0)));
            p.image(&image, all, [-50.0, -50.0, 50.0, 50.0], Filter::Smooth);
            p.restore();
            p.group(0.5, |p| {
                for (x, color) in [(290.0, 0x2060C0), (330.0, 0xC04020)] {
                    let mut path = Path::new();
                    path.ellipse([x, 120.0, x + 70.0, 190.0]);
                    p.fill(&path, &Brush::Solid(Color::rgb(color)), FillRule::NonZero);
                }
            });
            path.clear();
            path.move_to(20.0, 236.0).cubic_to(110.0, 190.0, 200.0, 270.0, 400.0, 216.0);
            p.stroke(&path, &ink, &Stroke { cap: Cap::Round, dash: &[0.0, 7.0], ..Stroke::new(3.0) });
        }
    }
}

#[cfg(windows)]
mod window {
    use std::cell::RefCell;

    use uui_controls::Slider;
    use uui_core::{Action, Env, Flex, NodeId, Scale, Ui};
    use uui_docs::{Choice, THEMES, make};
    use uui_platform_win32::{Content, Options, Surface};
    use uui_surfaces::Canvas;

    use super::drawing::{Gauge, LIVE, SIZE};

    type Handle = isize;

    #[repr(C)]
    struct Class {
        style: u32,
        procedure: unsafe extern "system" fn(Handle, u32, usize, isize) -> isize,
        extra: [i32; 2],
        handles: [Handle; 4],
        names: [*const u16; 2],
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        fn RegisterClassW(class: *const Class) -> u16;
        fn CreateWindowExW(extended: u32, class: *const u16, title: *const u16, style: u32, x: i32, y: i32, w: i32, h: i32, parent: Handle, menu: Handle, instance: Handle, data: *const u8) -> Handle;
        fn DefWindowProcW(hwnd: Handle, message: u32, w: usize, l: isize) -> isize;
        fn SendMessageW(hwnd: Handle, message: u32, w: usize, l: isize) -> isize;
        fn GetMessageW(message: *mut [usize; 6], hwnd: Handle, first: u32, last: u32) -> i32;
        fn TranslateMessage(message: *const [usize; 6]) -> i32;
        fn DispatchMessageW(message: *const [usize; 6]) -> isize;
        fn PostQuitMessage(code: i32);
        fn GetClientRect(hwnd: Handle, r: *mut [i32; 4]) -> i32;
    }

    #[link(name = "gdi32")]
    unsafe extern "system" {
        fn CreateCompatibleDC(dc: Handle) -> Handle;
        fn CreateDIBSection(dc: Handle, info: *const [u32; 11], usage: u32, bits: *mut *mut u32, section: Handle, offset: u32) -> Handle;
        fn SelectObject(dc: Handle, object: Handle) -> Handle;
        fn DeleteDC(dc: Handle) -> i32;
        fn DeleteObject(object: Handle) -> i32;
        fn GdiFlush() -> i32;
    }

    thread_local! {
        static SURFACE: RefCell<Option<Surface>> = const { RefCell::new(None) };
    }

    unsafe extern "system" fn procedure(hwnd: Handle, message: u32, w: usize, l: isize) -> isize {
        let surface = SURFACE.with(|s| s.try_borrow().ok().and_then(|s| s.clone())).filter(|s| s.handle() == hwnd);
        // SAFETY: the parameters as they came.
        let answer = surface.and_then(|s| s.message(hwnd, message, w, l)).unwrap_or_else(|| unsafe { DefWindowProcW(hwnd, message, w, l) });
        if message == 2 {
            // SAFETY: the window is gone, and the program ends.
            unsafe { PostQuitMessage(0) };
        }
        answer
    }

    struct Program {
        ui: Ui,
        gauge: NodeId,
        slider: NodeId,
    }

    impl Content for Program {
        fn ui(&mut self) -> &mut Ui {
            &mut self.ui
        }

        fn pump(&mut self) {
            while let Some(event) = self.ui.poll() {
                if let (true, Action::Value(value)) = (event.source == self.slider, event.action) {
                    // the app says what is drawn now, and where it is another
                    self.ui.get_mut::<Canvas<Gauge>>(self.gauge).expect("the gauge").change(Some(LIVE), |g| g.value = value);
                }
            }
        }
    }

    fn program() -> Program {
        let style = THEMES.iter().position(|t| t.id == "w10").expect("the theme");
        let (theme, frame) = make(&Choice { style, frame: style, ..Choice::default() });
        let mut ui = Ui::new(Env::new(theme, frame, Box::<uui_text_gdi::Gdi>::default()), Flex::column().pad(16).gap(12));
        let root = ui.root();
        let picture = (0..32 * 32u32).map(|i| if (i / 4 + i / 32 / 4) % 2 == 0 { 0xF0_D890 } else { 0x40_70A0 + i % 32 * 0x04_0000 }).collect();
        let row = ui.add(root, Flex::row());
        let gauge = ui.add(row, Canvas::new(SIZE, Gauge { value: 30, picture }).named("A gauge"));
        let slider = ui.add(root, Slider::new("Value", 0, 100).value(30));
        ui.focus_on(Some(slider));
        Program { ui, gauge, slider }
    }

    pub fn main() {
        let file = std::env::args().nth(1);
        let name: Vec<u16> = "A drawing\0".encode_utf16().collect();
        // for a file: with no frame, never active, not in the task bar and out of every screen
        let (extended, style, x, y, w, h) = if file.is_some() { (0x0800_0080, 0x9000_0000, -9000, -8000, 460, 340) } else { (0, 0x10CF_0000, 200, 120, 500, 400) };
        // SAFETY: a class and a window of this thread, whose strings live until the end.
        let hwnd = unsafe {
            RegisterClassW(&Class { style: 0, procedure, extra: [0; 2], handles: [0; 4], names: [std::ptr::null(), name.as_ptr()] });
            CreateWindowExW(extended, name.as_ptr(), name.as_ptr(), style, x, y, w, h, 0, 0, 0, std::ptr::null())
        };
        assert_ne!(hwnd, 0, "no window");
        let options = Options { quiet: file.is_some(), scale: file.is_some().then_some(Scale::ONE), ..Options::default() };
        let surface = Surface::attach(hwnd, Box::new(program()), options);
        SURFACE.set(Some(surface.clone()));
        if let Some(file) = file {
            surface.pretend_focus();
            let before = picture(hwnd);
            // End, and then the arrow to the left, as if they were pressed
            for key in [0x23, 0x25, 0x25] {
                // SAFETY: to our window.
                unsafe { SendMessageW(hwnd, 0x100, key, 0) };
            }
            let after = picture(hwnd);
            assert!(before.pixels != after.pixels, "the slider did not change the drawing");
            std::fs::write(file, uui_testkit::png(&after)).expect("write the picture");
            return;
        }
        let mut message = [0; 6];
        // SAFETY: the messages of this thread, in a place larger than one of them.
        unsafe {
            while GetMessageW(&mut message, 0, 0, 0) > 0 {
                TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
    }

    /// What the window paints, asked by `WM_PRINTCLIENT`.
    fn picture(hwnd: Handle) -> uui_testkit::Shot {
        let mut r = [0; 4];
        let mut bits = std::ptr::null_mut();
        // SAFETY: a bitmap of ours of the size that is asked for, read after all was drawn and before it goes.
        unsafe {
            GetClientRect(hwnd, &mut r);
            let (width, height) = (r[2], r[3]);
            let dc = CreateCompatibleDC(0);
            let mut info = [0u32; 11];
            (info[0], info[1], info[2], info[3]) = (40, width as u32, -height as u32, 32 << 16 | 1);
            let bitmap = CreateDIBSection(dc, &info, 0, &mut bits, 0, 0);
            assert_ne!(bitmap, 0);
            let old = SelectObject(dc, bitmap);
            SendMessageW(hwnd, 0x318, dc as usize, 4);
            GdiFlush();
            let pixels = std::slice::from_raw_parts(bits, (width * height) as usize).iter().map(|p| p & 0xFF_FFFF).collect();
            SelectObject(dc, old);
            DeleteObject(bitmap);
            DeleteDC(dc);
            uui_testkit::Shot { width, height, pixels }
        }
    }
}
