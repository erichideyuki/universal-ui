// SPDX-License-Identifier: MPL-2.0

//! The functions of Windows this crate calls, as published. Those that Windows
//! 95 does not have are looked up at run time, and `None` where they are missing.

use std::ffi::{CStr, c_void};
use std::ptr::null;
use std::sync::OnceLock;

pub type Handle = isize;
type HookProc = unsafe extern "system" fn(i32, usize, isize) -> isize;

#[repr(C)]
pub struct WndClassW {
    pub style: u32,
    pub procedure: unsafe extern "system" fn(Handle, u32, usize, isize) -> isize,
    pub class_extra: i32,
    pub window_extra: i32,
    pub instance: Handle,
    pub icon: Handle,
    pub cursor: Handle,
    pub background: Handle,
    pub menu: *const u16,
    pub name: *const u16,
}

#[repr(C)]
#[derive(Default)]
pub struct Msg {
    pub hwnd: Handle,
    pub message: u32,
    pub wparam: usize,
    pub lparam: isize,
    pub time: u32,
    pub point: [i32; 2],
}

/// `CWPSTRUCT`.
#[repr(C)]
pub struct SentMsg {
    pub lparam: isize,
    pub wparam: usize,
    pub message: u32,
    pub hwnd: Handle,
}

/// `WINDOWPOS`.
#[repr(C)]
pub struct WindowPos {
    pub hwnd: Handle,
    pub after: Handle,
    pub place: [i32; 4],
    pub flags: u32,
}

#[repr(C)]
#[derive(Default)]
pub struct PaintStruct {
    pub dc: Handle,
    pub erase: i32,
    pub rect: [i32; 4],
    pub restore: i32,
    pub update: i32,
    pub reserved: [u8; 32],
}

/// `BITMAPINFOHEADER`.
#[repr(C)]
pub struct BitmapInfo {
    size: u32,
    width: i32,
    height: i32,
    planes: u16,
    bits: u16,
    rest: [u32; 6],
}

impl BitmapInfo {
    /// 32 bits a pixel, the first row on top.
    pub fn new(width: i32, height: i32) -> BitmapInfo {
        BitmapInfo { size: 40, width, height: -height, planes: 1, bits: 32, rest: [0; 6] }
    }
}

/// `COMPOSITIONFORM`.
#[repr(C)]
pub struct CompositionForm {
    pub style: u32,
    pub point: [i32; 2],
    pub area: [i32; 4],
}

/// `TRACKMOUSEEVENT`.
#[repr(C)]
struct Track {
    size: u32,
    flags: u32,
    hwnd: Handle,
    time: u32,
}

/// `MEMORY_BASIC_INFORMATION`.
#[repr(C)]
#[derive(Default)]
struct MemoryInfo {
    base: usize,
    allocation: Handle,
    first_protection: u32,
    size: usize,
    state: [u32; 3],
}

/// `MONITORINFO`.
#[repr(C)]
struct MonitorInfo {
    size: u32,
    monitor: [i32; 4],
    work: [i32; 4],
    flags: u32,
}

#[link(name = "kernel32")]
unsafe extern "system" {
    pub fn GetModuleHandleW(name: *const u16) -> Handle;
    fn GetProcAddress(module: Handle, name: *const u8) -> *const c_void;
    fn GetTickCount() -> u32;
    fn GetLocaleInfoW(locale: u32, what: u32, data: *mut u16, room: i32) -> i32;
    fn QueryPerformanceCounter(count: *mut i64) -> i32;
    fn QueryPerformanceFrequency(each_second: *mut i64) -> i32;
    fn LoadLibraryW(name: *const u16) -> Handle;
    pub fn FreeLibrary(module: Handle) -> i32;
    pub fn FreeLibraryAndExitThread(module: Handle, code: u32) -> !;
    pub fn CreateThread(security: *mut c_void, stack: usize, run: unsafe extern "system" fn(*mut c_void) -> u32, data: *mut c_void, flags: u32, id: *mut u32) -> Handle;
    pub fn CloseHandle(handle: Handle) -> i32;
    pub fn GetCurrentThreadId() -> u32;
    fn VirtualQuery(address: *const c_void, info: *mut MemoryInfo, size: usize) -> usize;
    fn GlobalSize(memory: Handle) -> usize;
    pub fn GlobalAlloc(flags: u32, bytes: usize) -> Handle;
    pub fn GlobalFree(memory: Handle) -> Handle;
    pub fn GlobalLock(memory: Handle) -> *mut c_void;
    pub fn GlobalUnlock(memory: Handle) -> i32;
}

#[link(name = "user32")]
unsafe extern "system" {
    pub fn RegisterClassW(class: *const WndClassW) -> u16;
    pub fn UnregisterClassW(name: *const u16, instance: Handle) -> i32;
    pub fn RegisterWindowMessageW(name: *const u16) -> u32;
    pub fn CreateWindowExW(extended: u32, class: *const u16, title: *const u16, style: u32, x: i32, y: i32, w: i32, h: i32, parent: Handle, menu: Handle, instance: Handle, data: *const c_void) -> Handle;
    pub fn DestroyWindow(hwnd: Handle) -> i32;
    pub fn DefWindowProcW(hwnd: Handle, message: u32, w: usize, l: isize) -> isize;
    pub fn PostMessageW(hwnd: Handle, message: u32, w: usize, l: isize) -> i32;
    pub fn SetWindowsHookExW(kind: i32, f: HookProc, module: Handle, thread: u32) -> Handle;
    pub fn UnhookWindowsHookEx(hook: Handle) -> i32;
    pub fn CallNextHookEx(hook: Handle, code: i32, w: usize, l: isize) -> isize;
    pub fn GetParent(hwnd: Handle) -> Handle;
    pub fn GetWindowLongW(hwnd: Handle, what: i32) -> i32;
    pub fn SetWindowLongW(hwnd: Handle, what: i32, value: i32) -> i32;
    pub fn IsChild(parent: Handle, hwnd: Handle) -> i32;
    pub fn IsWindowVisible(hwnd: Handle) -> i32;
    pub fn IsIconic(hwnd: Handle) -> i32;
    pub fn InvalidateRect(hwnd: Handle, rect: *const [i32; 4], erase: i32) -> i32;
    pub fn BeginPaint(hwnd: Handle, paint: *mut PaintStruct) -> Handle;
    pub fn EndPaint(hwnd: Handle, paint: *const PaintStruct) -> i32;
    pub fn GetClientRect(hwnd: Handle, rect: *mut [i32; 4]) -> i32;
    pub fn GetUpdateRect(hwnd: Handle, rect: *mut [i32; 4], erase: i32) -> i32;
    pub fn GetWindow(hwnd: Handle, which: u32) -> Handle;
    pub fn GetWindowRect(hwnd: Handle, rect: *mut [i32; 4]) -> i32;
    pub fn ScrollDC(dc: Handle, dx: i32, dy: i32, scroll: *const [i32; 4], clip: *const [i32; 4], region: Handle, update: *mut [i32; 4]) -> i32;
    pub fn SetWindowPos(hwnd: Handle, after: Handle, x: i32, y: i32, w: i32, h: i32, flags: u32) -> i32;
    pub fn ClientToScreen(hwnd: Handle, point: *mut [i32; 2]) -> i32;
    pub fn ScreenToClient(hwnd: Handle, point: *mut [i32; 2]) -> i32;
    pub fn SetCapture(hwnd: Handle) -> Handle;
    pub fn GetCapture() -> Handle;
    pub fn ReleaseCapture() -> i32;
    pub fn LoadCursorW(instance: Handle, name: usize) -> Handle;
    pub fn SetCursor(cursor: Handle) -> Handle;
    pub fn SystemParametersInfoW(action: u32, number: u32, data: *mut c_void, flags: u32) -> i32;
    pub fn GetDC(hwnd: Handle) -> Handle;
    pub fn ReleaseDC(hwnd: Handle, dc: Handle) -> i32;
    pub fn GetKeyState(key: i32) -> i16;
    pub fn GetDoubleClickTime() -> u32;
    pub fn SetTimer(hwnd: Handle, id: usize, milliseconds: u32, f: *const c_void) -> usize;
    pub fn KillTimer(hwnd: Handle, id: usize) -> i32;
    pub fn CreateCaret(hwnd: Handle, bitmap: Handle, w: i32, h: i32) -> i32;
    pub fn SetCaretPos(x: i32, y: i32) -> i32;
    pub fn DestroyCaret() -> i32;
    pub fn OpenClipboard(hwnd: Handle) -> i32;
    pub fn CloseClipboard() -> i32;
    pub fn EmptyClipboard() -> i32;
    pub fn SetClipboardData(format: u32, memory: Handle) -> Handle;
    pub fn GetClipboardData(format: u32) -> Handle;
}

#[link(name = "gdi32")]
unsafe extern "system" {
    pub fn SetDIBitsToDevice(dc: Handle, x: i32, y: i32, w: u32, h: u32, sx: i32, sy: i32, start: u32, lines: u32, bits: *const u32, info: *const BitmapInfo, usage: u32) -> i32;
    pub fn GetDeviceCaps(dc: Handle, index: i32) -> i32;
    pub fn CreatePalette(palette: *const u32) -> Handle;
    pub fn SelectPalette(dc: Handle, palette: Handle, background: i32) -> Handle;
    pub fn RealizePalette(dc: Handle) -> u32;
    pub fn CreateCompatibleDC(dc: Handle) -> Handle;
    pub fn DeleteDC(dc: Handle) -> i32;
    pub fn CreateDIBSection(dc: Handle, info: *const BitmapInfo, usage: u32, bits: *mut *mut u32, section: Handle, offset: u32) -> Handle;
    pub fn SelectObject(dc: Handle, object: Handle) -> Handle;
    pub fn DeleteObject(object: Handle) -> i32;
    pub fn GdiFlush() -> i32;
    pub fn BitBlt(dc: Handle, x: i32, y: i32, w: i32, h: i32, from: Handle, sx: i32, sy: i32, how: u32) -> i32;
    pub fn GetClipBox(dc: Handle, rect: *mut [i32; 4]) -> i32;
    pub fn SaveDC(dc: Handle) -> i32;
    pub fn RestoreDC(dc: Handle, saved: i32) -> i32;
    pub fn ExcludeClipRect(dc: Handle, left: i32, top: i32, right: i32, bottom: i32) -> i32;
}

#[link(name = "imm32")]
unsafe extern "system" {
    pub fn ImmGetContext(hwnd: Handle) -> Handle;
    pub fn ImmReleaseContext(hwnd: Handle, context: Handle) -> i32;
    pub fn ImmSetCompositionWindow(context: Handle, form: *const CompositionForm) -> i32;
}

/// UTF-16 with a zero at the end.
pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

/// The module this code is in, which may be a DLL: its handle is the address where
/// it was loaded.
pub fn module() -> Handle {
    let mut info = MemoryInfo::default();
    // SAFETY: only asks about an address, that of this function; writes the
    // structure whose size it was told.
    unsafe { VirtualQuery(module as *const c_void, &mut info, size_of::<MemoryInfo>()) };
    info.allocation
}

/// A function of `user32` that an old system may not have, as the type `F` of
/// its published signature.
fn user<F: Copy>(name: &CStr) -> Option<F> {
    const { assert!(size_of::<F>() == size_of::<*const c_void>()) };
    // SAFETY: the names end in zero; the callers give the signature of the
    // function they name.
    unsafe {
        let f = GetProcAddress(GetModuleHandleW(wide("user32").as_ptr()), name.as_ptr().cast());
        (!f.is_null()).then(|| std::mem::transmute_copy(&f))
    }
}

/// Milliseconds since some moment. `GetTickCount` moves in steps of 16, which
/// is what a frame takes.
pub fn now() -> u32 {
    static EACH_SECOND: OnceLock<i64> = OnceLock::new();
    // SAFETY: they write one number each.
    unsafe {
        let hz = *EACH_SECOND.get_or_init(|| {
            let mut hz = 0;
            if QueryPerformanceFrequency(&mut hz) == 0 { 0 } else { hz }
        });
        let mut count = 0;
        if hz > 0 && QueryPerformanceCounter(&mut count) != 0 {
            (count / hz * 1000 + count % hz * 1000 / hz) as u32
        } else {
            GetTickCount()
        }
    }
}

/// `DwmFlush`: waits until the display is composed. From Windows Vista on.
pub fn dwm_flush() -> Option<unsafe extern "system" fn() -> i32> {
    static FLUSH: OnceLock<Option<unsafe extern "system" fn() -> i32>> = OnceLock::new();
    *FLUSH.get_or_init(|| {
        // SAFETY: a library of the system, which stays loaded, and the
        // published signature of the function.
        unsafe {
            // Windows 95 to XP do not have it
            let module = LoadLibraryW(wide("dwmapi.dll").as_ptr());
            let f = if module == 0 { null() } else { GetProcAddress(module, c"DwmFlush".as_ptr().cast()) };
            (!f.is_null()).then(|| std::mem::transmute::<*const c_void, unsafe extern "system" fn() -> i32>(f))
        }
    })
}

/// Keeps the module this code is in loaded until [`FreeLibrary`].
pub fn hold_module() -> Option<Handle> {
    type Get = unsafe extern "system" fn(u32, *const c_void, *mut Handle) -> i32;
    // SAFETY: the published signature; the address is of this module, and
    // `GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS` takes it as such.
    unsafe {
        let f = GetProcAddress(GetModuleHandleW(wide("kernel32").as_ptr()), c"GetModuleHandleExW".as_ptr().cast());
        let f = if f.is_null() { return None } else { std::mem::transmute::<*const c_void, Get>(f) };
        let mut module = 0;
        (f(4, hold_module as *const c_void, &mut module) != 0).then_some(module)
    }
}

/// Dots per inch where a window is.
pub fn dpi_of(hwnd: Handle) -> u32 {
    if hwnd != 0
        && let Some(f) = user::<unsafe extern "system" fn(Handle) -> u32>(c"GetDpiForWindow")
    {
        // SAFETY: only asks; 0 for a window that is not one.
        let dpi = unsafe { f(hwnd) };
        if dpi != 0 {
            return dpi;
        }
    }
    // before Windows 10 1607 all the screens have the same
    // SAFETY: the DC of the screen, given back; 88 is `LOGPIXELSX`.
    unsafe {
        let dc = GetDC(0);
        let dpi = GetDeviceCaps(dc, 88);
        ReleaseDC(0, dc);
        dpi.max(96).cast_unsigned()
    }
}

/// Draws in the real pixels of every display, where the system can. For a
/// program that is all ours, before its first window.
pub fn be_aware() {
    if let Some(f) = user::<unsafe extern "system" fn(isize) -> i32>(c"SetProcessDpiAwarenessContext") {
        // `DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2`
        // SAFETY: a plain number.
        unsafe { f(-4) };
    } else if let Some(f) = user::<unsafe extern "system" fn() -> i32>(c"SetProcessDPIAware") {
        // SAFETY: no parameters.
        unsafe { f() };
    }
}

/// Asks for `WM_MOUSELEAVE`. Windows 95 has none: there a control stays lit
/// until the pointer comes back.
pub fn track_leave(hwnd: Handle) {
    if let Some(f) = user::<unsafe extern "system" fn(*mut Track) -> i32>(c"TrackMouseEvent") {
        let mut track = Track { size: size_of::<Track>() as u32, flags: 2, hwnd, time: 0 };
        // SAFETY: the structure of the function, `TME_LEAVE`.
        unsafe { f(&mut track) };
    }
}

/// The part of the screen for programs, of the monitor where a window is;
/// `None` when it is on no monitor.
pub fn work_area(hwnd: Handle) -> Option<[i32; 4]> {
    type FromWindow = unsafe extern "system" fn(Handle, u32) -> Handle;
    type Info = unsafe extern "system" fn(Handle, *mut MonitorInfo) -> i32;
    if let (Some(from), Some(info)) = (user::<FromWindow>(c"MonitorFromWindow"), user::<Info>(c"GetMonitorInfoW")) {
        let mut m = MonitorInfo { size: size_of::<MonitorInfo>() as u32, monitor: [0; 4], work: [0; 4], flags: 0 };
        // SAFETY: 0 asks for no substitute; writes the structure whose size it
        // was told.
        return unsafe {
            let monitor = from(hwnd, 0);
            (monitor != 0 && info(monitor, &mut m) != 0).then_some(m.work)
        };
    }
    let mut work = [0i32; 4];
    // SAFETY: `SPI_GETWORKAREA` writes one rectangle.
    unsafe { SystemParametersInfoW(0x30, 0, work.as_mut_ptr().cast(), 0) };
    Some(work)
}

/// Pictures a second of the monitor a window is on; `None` when it is on none,
/// or the system does not tell. A driver may say 0 or 1, for "its own".
pub fn refresh_of(hwnd: Handle) -> Option<u32> {
    /// `MONITORINFOEXW`.
    #[repr(C)]
    struct Named {
        info: MonitorInfo,
        device: [u16; 32],
    }
    /// `DEVMODEW`, with names only for what is used here.
    #[repr(C)]
    struct Mode {
        device: [u16; 32],
        versions: [u16; 2],
        size: u16,
        extra: u16,
        fields: u32,
        rest: [u32; 27],
        frequency: u32,
        last: [u32; 8],
    }
    const { assert!(size_of::<Mode>() == 220 && std::mem::offset_of!(Mode, frequency) == 184) };
    type FromWindow = unsafe extern "system" fn(Handle, u32) -> Handle;
    type Info = unsafe extern "system" fn(Handle, *mut Named) -> i32;
    type Settings = unsafe extern "system" fn(*const u16, u32, *mut Mode) -> i32;
    let from = user::<FromWindow>(c"MonitorFromWindow")?;
    let info = user::<Info>(c"GetMonitorInfoW")?;
    let settings = user::<Settings>(c"EnumDisplaySettingsW")?;
    let mut named = Named { info: MonitorInfo { size: size_of::<Named>() as u32, monitor: [0; 4], work: [0; 4], flags: 0 }, device: [0; 32] };
    let mut mode = Mode { device: [0; 32], versions: [0; 2], size: size_of::<Mode>() as u16, extra: 0, fields: 0, rest: [0; 27], frequency: 0, last: [0; 8] };
    // SAFETY: 0 asks for no substitute; the structures say their sizes, and the
    // name of the device ends in zero. The number is `ENUM_CURRENT_SETTINGS`.
    unsafe {
        let monitor = from(hwnd, 0);
        (monitor != 0 && info(monitor, &mut named) != 0 && settings(named.device.as_ptr(), u32::MAX, &mut mode) != 0).then_some(mode.frequency)
    }
}

/// The window that a control is in; 0 for one with a frame.
pub fn parent_of(hwnd: Handle) -> Handle {
    // the parent of a window that is not a child is its owner
    // SAFETY: only asks; `GWL_STYLE` and `WS_CHILD`.
    unsafe { if GetWindowLongW(hwnd, -16) & 0x4000_0000 != 0 { GetParent(hwnd) } else { 0 } }
}

/// The window with a frame that a control is in.
pub fn root_of(hwnd: Handle) -> Handle {
    let mut at = hwnd;
    loop {
        let parent = parent_of(at);
        if parent == 0 {
            return at;
        }
        at = parent;
    }
}

/// Takes `WS_EX_LAYOUTRTL` from a window; whether it was there. The tree turns itself over, and GDI would do
/// it again. After it the points of the window count from the left.
pub fn take_mirroring(hwnd: Handle) -> bool {
    // SAFETY: a style of a window, `GWL_EXSTYLE`; what it shows is painted again, as published.
    unsafe {
        let style = GetWindowLongW(hwnd, -20);
        let on = style & 0x0040_0000 != 0;
        if on {
            SetWindowLongW(hwnd, -20, style & !0x0040_0000);
            InvalidateRect(hwnd, null(), 1);
        }
        on
    }
}

/// The language of the system is read from right to left.
pub fn reads_right_to_left() -> bool {
    // SAFETY: the published signature, of Windows 2000 on.
    let language = unsafe {
        let f = GetProcAddress(GetModuleHandleW(wide("kernel32").as_ptr()), c"GetUserDefaultUILanguage".as_ptr().cast());
        if f.is_null() { 0x400 } else { std::mem::transmute::<*const c_void, unsafe extern "system" fn() -> u16>(f)().into() }
    };
    reads(language)
}

/// A language is read from right to left; `LOCALE_USER_DEFAULT` is 0x400.
fn reads(language: u32) -> bool {
    let mut data = [0u16; 32];
    // SAFETY: writes at most what there is room for; an old system answers 0 to what it does not know.
    let mut ask = |what| unsafe { GetLocaleInfoW(language, what, data.as_mut_ptr(), 32) > 0 }.then_some(data);
    // `LOCALE_IREADINGLAYOUT`, a digit; before Windows 7 bit 123 of `LOCALE_FONTSIGNATURE`
    ask(0x70).map(|d| d[0] == u16::from(b'1')).or_else(|| ask(0x58).map(|d| d[7] & 1 << 11 != 0)).unwrap_or(false)
}

/// `UpdateLayeredWindow`, of Windows 2000 on.
pub type UpdateLayered = unsafe extern "system" fn(Handle, Handle, *const [i32; 2], *const [i32; 2], Handle, *const [i32; 2], u32, *const u32, u32) -> i32;

pub fn update_layered() -> Option<UpdateLayered> {
    user(c"UpdateLayeredWindow")
}

/// The user wants things to move.
pub fn motion() -> bool {
    let mut on = 1i32;
    // SAFETY: `SPI_GETCLIENTAREAANIMATION` writes one BOOL; a system without it
    // leaves the value alone.
    unsafe { SystemParametersInfoW(0x1042, 0, (&raw mut on).cast(), 0) };
    on != 0
}

pub fn copy(hwnd: Handle, text: &str) {
    let text = wide(&text.replace("\r\n", "\n").replace('\n', "\r\n"));
    // SAFETY: the memory is as long as what is written, and is the
    // clipboard's after it takes it.
    unsafe {
        if OpenClipboard(hwnd) == 0 {
            return;
        }
        EmptyClipboard();
        let memory = GlobalAlloc(2, text.len() * 2);
        let to = GlobalLock(memory).cast::<u16>();
        if !to.is_null() {
            to.copy_from_nonoverlapping(text.as_ptr(), text.len());
            GlobalUnlock(memory);
            // `CF_UNICODETEXT`
            if SetClipboardData(13, memory) == 0 {
                GlobalFree(memory);
            }
        }
        CloseClipboard();
    }
}

/// The text in a block of memory, up to a zero or to the end of the block: it
/// comes from another program, which may have left the zero out.
fn text_in(memory: Handle) -> String {
    // SAFETY: nothing is read out of the block, which stays locked meanwhile; a
    // handle of 0 has no size and no address.
    let units = unsafe {
        let room = GlobalSize(memory) / 2;
        let from = GlobalLock(memory).cast::<u16>();
        if from.is_null() {
            return String::new();
        }
        let units: Vec<u16> = (0..room).map(|i| from.add(i).read_unaligned()).take_while(|u| *u != 0).collect();
        GlobalUnlock(memory);
        units
    };
    String::from_utf16_lossy(&units).replace("\r\n", "\n")
}

pub fn pasted(hwnd: Handle) -> String {
    // SAFETY: the memory is valid while the clipboard is open.
    unsafe {
        if OpenClipboard(hwnd) == 0 {
            return String::new();
        }
        let memory = GetClipboardData(13);
        let text = if memory == 0 { String::new() } else { text_in(memory) };
        CloseClipboard();
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_language_tells_its_side() {
        // Hebrew, Arabic, Persian; English, Japanese
        assert_eq!([0x40D, 0x401, 0x429, 0x409, 0x411].map(reads), [true, true, true, false, false]);
        reads_right_to_left();
    }

    #[test]
    fn a_text_ends_with_its_memory() {
        let block = |units: &[u16]| unsafe {
            let memory = GlobalAlloc(2, units.len() * 2);
            GlobalLock(memory).cast::<u16>().copy_from_nonoverlapping(units.as_ptr(), units.len());
            GlobalUnlock(memory);
            let text = text_in(memory);
            let room = GlobalSize(memory) / 2;
            GlobalFree(memory);
            (text, room)
        };
        assert_eq!(block(&[0x61, 13, 10, 0x62, 0, 0x63]).0, "a\nb");
        let (text, room) = block(&[0x61; 64]);
        assert!(text.starts_with(&"a".repeat(64)) && text.encode_utf16().count() <= room, "{}", text.len());
        assert_eq!(text_in(0), "");
    }
}
