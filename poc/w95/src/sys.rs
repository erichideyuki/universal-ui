// SPDX-License-Identifier: MPL-2.0

//! The functions of Windows used here, as published, and only those that
//! Windows 95 has. A function that is not there stops the whole program from
//! loading, so `ddraw.dll` is asked for at run time.

use core::ffi::c_void;
use core::ptr::{null, null_mut};

pub type Handle = isize;
pub type WndProc = unsafe extern "system" fn(Handle, u32, usize, isize) -> isize;

#[repr(C)]
pub struct WndClass {
    pub style: u32,
    pub proc_: WndProc,
    pub extra: [i32; 2],
    pub instance: Handle,
    pub icon: Handle,
    pub cursor: Handle,
    pub background: Handle,
    pub menu: *const u8,
    pub name: *const u8,
}

#[repr(C)]
#[derive(Default)]
pub struct Msg {
    pub hwnd: Handle,
    pub message: u32,
    pub w: usize,
    pub l: isize,
    pub time: u32,
    pub at: [i32; 2],
}

#[repr(C)]
#[derive(Default)]
pub struct PaintStruct {
    pub dc: Handle,
    pub erase: i32,
    pub rect: [i32; 4],
    pub rest: [u32; 10],
}

/// `BITMAPV4HEADER` up to the masks, or `BITMAPINFO` with three of them.
#[repr(C)]
pub struct BitmapInfo {
    size: u32,
    width: i32,
    height: i32,
    planes: u16,
    bits: u16,
    compression: u32,
    rest: [u32; 5],
    masks: [u32; 3],
}

impl BitmapInfo {
    /// The first row on top; 16 bits are 5, 6 and 5.
    pub fn new(width: i32, height: i32, bits: u16) -> BitmapInfo {
        let fields = bits == 16;
        BitmapInfo { size: 40, width, height: -height, planes: 1, bits, compression: if fields { 3 } else { 0 }, rest: [0; 5], masks: [0xF800, 0x07E0, 0x001F] }
    }
}

/// `BITMAPINFO` of 8 bits whose table has the numbers of the palette in use
/// (`DIB_PAL_COLORS`).
#[repr(C)]
pub struct Indexed {
    header: [u32; 10],
    table: [u16; 256],
}

impl Indexed {
    pub fn new(width: i32, height: i32) -> Indexed {
        Indexed { header: [40, width as u32, -height as u32, 1 | 8 << 16, 0, 0, 0, 0, 0, 0], table: core::array::from_fn(|i| i as u16) }
    }
}

#[link(name = "kernel32", kind = "raw-dylib", import_name_type = "undecorated")]
unsafe extern "system" {
    pub fn GetModuleHandleA(name: *const u8) -> Handle;
    pub fn GetProcessHeap() -> Handle;
    pub fn HeapAlloc(heap: Handle, flags: u32, bytes: usize) -> *mut u8;
    pub fn HeapReAlloc(heap: Handle, flags: u32, p: *mut u8, bytes: usize) -> *mut u8;
    pub fn HeapFree(heap: Handle, flags: u32, p: *mut u8) -> i32;
    pub fn GetCommandLineA() -> *const u8;
    pub fn GetTickCount() -> u32;
    pub fn GetVersion() -> u32;
    pub fn GetLastError() -> u32;
    pub fn SetLastError(code: u32);
    pub fn Sleep(ms: u32);
    pub fn QueryPerformanceCounter(count: *mut u64) -> i32;
    pub fn QueryPerformanceFrequency(count: *mut u64) -> i32;
    pub fn GlobalMemoryStatus(status: *mut [u32; 8]);
    pub fn LoadLibraryA(name: *const u8) -> Handle;
    pub fn GetProcAddress(module: Handle, name: *const u8) -> *const c_void;
    pub fn CreateThread(security: *const c_void, stack: usize, run: unsafe extern "system" fn(usize) -> u32, param: usize, flags: u32, id: *mut u32) -> Handle;
    pub fn SetThreadPriority(thread: Handle, priority: i32) -> i32;
    pub fn CreateEventA(security: *const c_void, manual: i32, on: i32, name: *const u8) -> Handle;
    pub fn SetEvent(event: Handle) -> i32;
    pub fn WaitForSingleObject(object: Handle, ms: u32) -> u32;
    pub fn CreateFileA(name: *const u8, access: u32, share: u32, security: *const c_void, disposition: u32, flags: u32, template: Handle) -> Handle;
    pub fn WriteFile(file: Handle, bytes: *const u8, len: u32, written: *mut u32, overlapped: *mut c_void) -> i32;
    pub fn CloseHandle(handle: Handle) -> i32;
    pub fn ExitProcess(code: u32) -> !;
}

#[link(name = "user32", kind = "raw-dylib", import_name_type = "undecorated")]
unsafe extern "system" {
    pub fn RegisterClassA(class: *const WndClass) -> u16;
    pub fn CreateWindowExA(ex: u32, class: *const u8, title: *const u8, style: u32, x: i32, y: i32, w: i32, h: i32, parent: Handle, menu: Handle, instance: Handle, param: *const c_void) -> Handle;
    pub fn DefWindowProcA(hwnd: Handle, message: u32, w: usize, l: isize) -> isize;
    pub fn GetMessageA(msg: *mut Msg, hwnd: Handle, min: u32, max: u32) -> i32;
    pub fn DispatchMessageA(msg: *const Msg) -> isize;
    pub fn PostMessageA(hwnd: Handle, message: u32, w: usize, l: isize) -> i32;
    pub fn PostQuitMessage(code: i32);
    pub fn DestroyWindow(hwnd: Handle) -> i32;
    pub fn ShowWindow(hwnd: Handle, how: i32) -> i32;
    pub fn SetForegroundWindow(hwnd: Handle) -> i32;
    pub fn BeginPaint(hwnd: Handle, paint: *mut PaintStruct) -> Handle;
    pub fn EndPaint(hwnd: Handle, paint: *const PaintStruct) -> i32;
    pub fn GetDC(hwnd: Handle) -> Handle;
    pub fn GetUpdateRect(hwnd: Handle, rect: *mut [i32; 4], erase: i32) -> i32;
    pub fn ScrollDC(dc: Handle, dx: i32, dy: i32, scroll: *const [i32; 4], clip: *const [i32; 4], region: Handle, update: *mut [i32; 4]) -> i32;
    pub fn ReleaseDC(hwnd: Handle, dc: Handle) -> i32;
    pub fn LoadCursorA(instance: Handle, name: usize) -> Handle;
    pub fn SetCursorPos(x: i32, y: i32) -> i32;
    pub fn SetTimer(hwnd: Handle, id: usize, ms: u32, call: *const c_void) -> usize;
    pub fn KillTimer(hwnd: Handle, id: usize) -> i32;
    pub fn EnumDisplaySettingsA(device: *const u8, mode: u32, out: *mut DevMode) -> i32;
    pub fn ExitWindowsEx(how: u32, reserved: u32) -> i32;
    pub fn ChangeDisplaySettingsA(mode: *const DevMode, flags: u32) -> i32;
}

#[link(name = "gdi32", kind = "raw-dylib", import_name_type = "undecorated")]
unsafe extern "system" {
    pub fn SetDIBitsToDevice(dc: Handle, x: i32, y: i32, w: u32, h: u32, sx: i32, sy: i32, start: u32, lines: u32, bits: *const c_void, info: *const BitmapInfo, usage: u32) -> i32;
    pub fn GetDeviceCaps(dc: Handle, index: i32) -> i32;
    pub fn CreateCompatibleDC(dc: Handle) -> Handle;
    pub fn CreateDIBSection(dc: Handle, info: *const BitmapInfo, usage: u32, bits: *mut *mut c_void, section: Handle, offset: u32) -> Handle;
    pub fn SelectObject(dc: Handle, object: Handle) -> Handle;
    pub fn DeleteObject(object: Handle) -> i32;
    pub fn DeleteDC(dc: Handle) -> i32;
    pub fn BitBlt(dc: Handle, x: i32, y: i32, w: i32, h: i32, from: Handle, sx: i32, sy: i32, how: u32) -> i32;
    pub fn GdiFlush() -> i32;
    pub fn CreateFontW(height: i32, width: i32, escapement: i32, orientation: i32, weight: i32, italic: u32, underline: u32, strike: u32, charset: u32, precision: u32, clip: u32, quality: u32, pitch: u32, face: *const u16) -> Handle;
    pub fn GetTextMetricsW(dc: Handle, metrics: *mut [i32; 16]) -> i32;
    pub fn GetTextFaceW(dc: Handle, len: i32, name: *mut u16) -> i32;
    pub fn GetTextExtentPoint32W(dc: Handle, text: *const u16, len: i32, size: *mut [i32; 2]) -> i32;
    pub fn TextOutW(dc: Handle, x: i32, y: i32, text: *const u16, len: i32) -> i32;
}

#[link(name = "winmm", kind = "raw-dylib", import_name_type = "undecorated")]
unsafe extern "system" {
    pub fn timeGetTime() -> u32;
    pub fn timeBeginPeriod(ms: u32) -> u32;
    pub fn timeSetEvent(delay: u32, resolution: u32, call: unsafe extern "system" fn(u32, u32, usize, usize, usize), user: usize, how: u32) -> u32;
    pub fn timeKillEvent(id: u32) -> u32;
}

/// `DEVMODEA`, of which only the display part is used.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DevMode {
    device: [u8; 32],
    versions: [u16; 2],
    size: u16,
    extra: u16,
    fields: u32,
    printer: [u8; 60],
    pub bits: u32,
    pub width: u32,
    pub height: u32,
    flags: u32,
    pub hertz: u32,
    rest: [u32; 6],
}

impl DevMode {
    pub fn new() -> DevMode {
        DevMode { device: [0; 32], versions: [0x401; 2], size: 148, extra: 0, fields: 0, printer: [0; 60], bits: 0, width: 0, height: 0, flags: 0, hertz: 0, rest: [0; 6] }
    }

    /// Asks for this mode; 0 is done. The rate is asked for when it is not 0.
    /// `keep` writes it for the next start of the system.
    pub fn enter(mut self, keep: bool) -> i32 {
        self.fields = 0x1C_0000 | if self.hertz != 0 { 0x40_0000 } else { 0 };
        // SAFETY: a whole structure, with its size in it.
        unsafe { ChangeDisplaySettingsA(&self, keep.into()) }
    }
}

const _: () = assert!(size_of::<DevMode>() == 148);

/// `IDirectDraw`, from the documented order of its methods.
#[derive(Clone, Copy)]
pub struct DirectDraw(*mut *const usize);

impl DirectDraw {
    /// `None` where there is no `ddraw.dll` or it does not start. It stays loaded.
    pub fn new() -> Option<DirectDraw> {
        // SAFETY: the names end in zero; the function has this published shape.
        unsafe {
            let module = LoadLibraryA(b"ddraw.dll\0".as_ptr());
            let create = if module == 0 { null() } else { GetProcAddress(module, b"DirectDrawCreate\0".as_ptr()) };
            if create.is_null() {
                return None;
            }
            let create: unsafe extern "system" fn(*const c_void, *mut *mut *const usize, *const c_void) -> i32 = core::mem::transmute(create);
            let mut out = null_mut();
            (create(null(), &mut out, null()) >= 0 && !out.is_null()).then_some(DirectDraw(out))
        }
    }

    /// The address of a method, by its place.
    unsafe fn method(self, at: usize) -> usize {
        // SAFETY: an interface starts with the address of its list of methods.
        unsafe { *(*self.0).add(at) }
    }

    /// `GetMonitorFrequency`: the answer and the rate.
    pub fn frequency(self) -> (i32, u32) {
        let mut hz = 0;
        // SAFETY: method 15 has this shape.
        let r = unsafe { core::mem::transmute::<usize, unsafe extern "system" fn(*mut *const usize, *mut u32) -> i32>(self.method(15))(self.0, &mut hz) };
        (r, hz)
    }

    /// `GetScanLine`: the answer and the line being shown.
    pub fn line(self) -> (i32, u32) {
        let mut line = 0;
        // SAFETY: method 16 has this shape.
        let r = unsafe { core::mem::transmute::<usize, unsafe extern "system" fn(*mut *const usize, *mut u32) -> i32>(self.method(16))(self.0, &mut line) };
        (r, line)
    }

    /// Takes the whole screen for a window, in another mode; 0 is done.
    pub fn enter(self, window: Handle, width: u32, height: u32, bits: u32) -> i32 {
        // SAFETY: methods 20 and 21 have these shapes; 0x51 is exclusive, full
        // screen and with the modes of 320 pixels.
        unsafe {
            let r = core::mem::transmute::<usize, unsafe extern "system" fn(*mut *const usize, Handle, u32) -> i32>(self.method(20))(self.0, window, 0x51);
            if r < 0 { r } else { core::mem::transmute::<usize, unsafe extern "system" fn(*mut *const usize, u32, u32, u32) -> i32>(self.method(21))(self.0, width, height, bits) }
        }
    }

    /// Back to the mode of the system.
    pub fn leave(self) {
        // SAFETY: method 19 has only the object.
        unsafe { core::mem::transmute::<usize, unsafe extern "system" fn(*mut *const usize) -> i32>(self.method(19))(self.0) };
    }

    /// `WaitForVerticalBlank`, until it begins.
    pub fn wait(self) -> i32 {
        // SAFETY: method 22 has this shape; 1 is `DDWAITVB_BLOCKBEGIN`.
        unsafe { core::mem::transmute::<usize, unsafe extern "system" fn(*mut *const usize, u32, Handle) -> i32>(self.method(22))(self.0, 1, 0) }
    }
}

// SAFETY: the thread that waits for the display only calls `wait`.
unsafe impl Send for DirectDraw {}

/// Writes a file; the name ends in zero.
///
/// # Safety
///
/// `name` ends in zero.
pub unsafe fn write_file(name: &[u8], data: &[u8]) -> bool {
    // SAFETY: as the caller says.
    unsafe {
        let file = CreateFileA(name.as_ptr(), 0x4000_0000, 0, null(), 2, 0x80, 0);
        if file == -1 {
            return false;
        }
        let mut written = 0;
        let ok = WriteFile(file, data.as_ptr(), data.len() as u32, &mut written, null_mut()) != 0;
        CloseHandle(file);
        ok && written as usize == data.len()
    }
}

/// What came after the name of the program.
pub fn arguments() -> &'static str {
    // SAFETY: the text of the system ends in zero and stays.
    unsafe {
        let text = core::ffi::CStr::from_ptr(GetCommandLineA().cast()).to_str().unwrap_or("");
        match text.strip_prefix('"') {
            Some(t) => t.split_once('"').map_or("", |t| t.1),
            None => text.split_once(' ').map_or("", |t| t.1),
        }
    }
}

/// The counter of the system.
pub fn count() -> u64 {
    let mut n = 0;
    // SAFETY: writes one number.
    unsafe { QueryPerformanceCounter(&mut n) };
    n
}

/// Its steps in a second.
pub fn frequency() -> u64 {
    let mut n = 0;
    // SAFETY: writes one number.
    unsafe { QueryPerformanceFrequency(&mut n) };
    n.max(1)
}
