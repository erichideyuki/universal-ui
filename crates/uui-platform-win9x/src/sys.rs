// SPDX-License-Identifier: MPL-2.0

//! The functions of Windows called here, as published, and only those that
//! Windows 95 has: one that is not there stops the program from loading.
//!
//! On x86 they are bound without the import libraries of the Windows SDK, so a
//! program for Windows 95 needs only the Rust toolchain.

use core::ffi::c_void;

pub type Handle = isize;
pub type Procedure = unsafe extern "system" fn(Handle, u32, usize, isize) -> isize;

#[repr(C)]
pub struct WndClass {
    pub style: u32,
    pub procedure: Procedure,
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

/// `POINT`, where it goes by value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Point(pub i32, pub i32);

/// `BITMAPINFOHEADER` with the three masks of 16 bits (5, 6 and 5).
#[repr(C)]
pub struct BitmapInfo {
    header: [u32; 10],
    masks: [u32; 3],
}

impl BitmapInfo {
    /// The first row on top.
    pub fn new(width: i32, height: i32, bits: u16) -> BitmapInfo {
        BitmapInfo { header: [40, width as u32, (-height) as u32, 1 | u32::from(bits) << 16, if bits == 16 { 3 } else { 0 }, 0, 0, 0, 0, 0], masks: [0xF800, 0x07E0, 0x001F] }
    }
}

#[cfg_attr(target_arch = "x86", link(name = "kernel32", kind = "raw-dylib", import_name_type = "undecorated"))]
#[cfg_attr(not(target_arch = "x86"), link(name = "kernel32"))]
unsafe extern "system" {
    pub fn GetModuleHandleA(name: *const u8) -> Handle;
    pub fn GetCurrentThreadId() -> u32;
    pub fn GetCommandLineA() -> *const u8;
    pub fn QueryPerformanceCounter(count: *mut u64) -> i32;
    pub fn QueryPerformanceFrequency(count: *mut u64) -> i32;
    pub fn GlobalAlloc(flags: u32, bytes: usize) -> Handle;
    pub fn GlobalLock(memory: Handle) -> *mut u8;
    pub fn GlobalUnlock(memory: Handle) -> i32;
    pub fn GlobalFree(memory: Handle) -> Handle;
    pub fn GlobalSize(memory: Handle) -> usize;
    pub fn MultiByteToWideChar(page: u32, flags: u32, text: *const u8, len: i32, out: *mut u16, room: i32) -> i32;
    pub fn WideCharToMultiByte(page: u32, flags: u32, text: *const u16, len: i32, out: *mut u8, room: i32, other: *const u8, used: *mut i32) -> i32;
    pub fn CreateFileA(name: *const u8, access: u32, share: u32, security: *const c_void, how: u32, flags: u32, template: Handle) -> Handle;
    pub fn WriteFile(file: Handle, bytes: *const u8, len: u32, written: *mut u32, overlapped: *mut c_void) -> i32;
    pub fn CloseHandle(handle: Handle) -> i32;
}

#[cfg(feature = "runtime")]
#[cfg_attr(target_arch = "x86", link(name = "kernel32", kind = "raw-dylib", import_name_type = "undecorated"))]
#[cfg_attr(not(target_arch = "x86"), link(name = "kernel32"))]
unsafe extern "system" {
    pub fn GetProcessHeap() -> Handle;
    pub fn HeapAlloc(heap: Handle, flags: u32, bytes: usize) -> *mut u8;
    pub fn HeapReAlloc(heap: Handle, flags: u32, p: *mut u8, bytes: usize) -> *mut u8;
    pub fn HeapFree(heap: Handle, flags: u32, p: *mut u8) -> i32;
    pub fn ExitProcess(code: u32) -> !;
}

#[cfg_attr(target_arch = "x86", link(name = "user32", kind = "raw-dylib", import_name_type = "undecorated"))]
#[cfg_attr(not(target_arch = "x86"), link(name = "user32"))]
unsafe extern "system" {
    pub fn RegisterClassA(class: *const WndClass) -> u16;
    pub fn RegisterWindowMessageA(name: *const u8) -> u32;
    pub fn CreateWindowExA(ex: u32, class: *const u8, title: *const u8, style: u32, x: i32, y: i32, w: i32, h: i32, parent: Handle, menu: Handle, instance: Handle, param: *const c_void) -> Handle;
    pub fn DefWindowProcA(hwnd: Handle, message: u32, w: usize, l: isize) -> isize;
    pub fn PeekMessageA(msg: *mut Msg, hwnd: Handle, min: u32, max: u32, remove: u32) -> i32;
    pub fn TranslateMessage(msg: *const Msg) -> i32;
    pub fn DispatchMessageA(msg: *const Msg) -> isize;
    pub fn PostMessageA(hwnd: Handle, message: u32, w: usize, l: isize) -> i32;
    pub fn SendMessageA(hwnd: Handle, message: u32, w: usize, l: isize) -> isize;
    pub fn PostQuitMessage(code: i32);
    pub fn MsgWaitForMultipleObjects(count: u32, handles: *const Handle, all: i32, ms: u32, wakes: u32) -> u32;
    pub fn ShowWindow(hwnd: Handle, how: i32) -> i32;
    pub fn SetForegroundWindow(hwnd: Handle) -> i32;
    pub fn SetWindowTextA(hwnd: Handle, text: *const u8) -> i32;
    pub fn SetWindowRgn(hwnd: Handle, region: Handle, redraw: i32) -> i32;
    pub fn GetClientRect(hwnd: Handle, rect: *mut [i32; 4]) -> i32;
    pub fn GetUpdateRect(hwnd: Handle, rect: *mut [i32; 4], erase: i32) -> i32;
    pub fn InvalidateRect(hwnd: Handle, rect: *const [i32; 4], erase: i32) -> i32;
    pub fn ScreenToClient(hwnd: Handle, point: *mut [i32; 2]) -> i32;
    pub fn ClientToScreen(hwnd: Handle, point: *mut [i32; 2]) -> i32;
    pub fn GetCursorPos(point: *mut [i32; 2]) -> i32;
    pub fn WindowFromPoint(point: Point) -> Handle;
    pub fn IsZoomed(hwnd: Handle) -> i32;
    pub fn IsIconic(hwnd: Handle) -> i32;
    pub fn IsWindowVisible(hwnd: Handle) -> i32;
    pub fn ValidateRect(hwnd: Handle, rect: *const [i32; 4]) -> i32;
    pub fn BeginPaint(hwnd: Handle, paint: *mut PaintStruct) -> Handle;
    pub fn EndPaint(hwnd: Handle, paint: *const PaintStruct) -> i32;
    pub fn GetDC(hwnd: Handle) -> Handle;
    pub fn PaintDesktop(dc: Handle) -> i32;
    pub fn GetSysColor(which: i32) -> u32;
    pub fn ReleaseDC(hwnd: Handle, dc: Handle) -> i32;
    pub fn ScrollDC(dc: Handle, dx: i32, dy: i32, scroll: *const [i32; 4], clip: *const [i32; 4], region: Handle, update: *mut [i32; 4]) -> i32;
    pub fn LoadCursorA(instance: Handle, name: usize) -> Handle;
    pub fn SetCursor(cursor: Handle) -> Handle;
    pub fn SetCapture(hwnd: Handle) -> Handle;
    pub fn ReleaseCapture() -> i32;
    pub fn GetKeyState(key: i32) -> i16;
    pub fn GetDoubleClickTime() -> u32;
    pub fn RegisterHotKey(hwnd: Handle, id: i32, mods: u32, key: u32) -> i32;
    pub fn GetSystemMetrics(what: i32) -> i32;
    pub fn GetForegroundWindow() -> Handle;
    pub fn SetWindowPos(hwnd: Handle, after: Handle, x: i32, y: i32, w: i32, h: i32, flags: u32) -> i32;
    pub fn DestroyWindow(hwnd: Handle) -> i32;
    pub fn SetTimer(hwnd: Handle, id: usize, ms: u32, call: *const c_void) -> usize;
    pub fn KillTimer(hwnd: Handle, id: usize) -> i32;
    pub fn SystemParametersInfoA(what: u32, n: u32, p: *mut c_void, how: u32) -> i32;
    pub fn OpenClipboard(hwnd: Handle) -> i32;
    pub fn CloseClipboard() -> i32;
    pub fn EmptyClipboard() -> i32;
    pub fn SetClipboardData(format: u32, memory: Handle) -> Handle;
    pub fn GetClipboardData(format: u32) -> Handle;
}

#[cfg_attr(target_arch = "x86", link(name = "gdi32", kind = "raw-dylib", import_name_type = "undecorated"))]
#[cfg_attr(not(target_arch = "x86"), link(name = "gdi32"))]
unsafe extern "system" {
    pub fn SetDIBitsToDevice(dc: Handle, x: i32, y: i32, w: u32, h: u32, sx: i32, sy: i32, start: u32, lines: u32, bits: *const c_void, info: *const BitmapInfo, usage: u32) -> i32;
    pub fn GetDeviceCaps(dc: Handle, index: i32) -> i32;
    pub fn GetClipBox(dc: Handle, rect: *mut [i32; 4]) -> i32;
    pub fn ExcludeClipRect(dc: Handle, left: i32, top: i32, right: i32, bottom: i32) -> i32;
    pub fn SaveDC(dc: Handle) -> i32;
    pub fn RestoreDC(dc: Handle, saved: i32) -> i32;
    pub fn BitBlt(dc: Handle, x: i32, y: i32, w: i32, h: i32, from: Handle, sx: i32, sy: i32, how: u32) -> i32;
    pub fn GdiFlush() -> i32;
    pub fn CreatePalette(palette: *const u32) -> Handle;
    pub fn SelectPalette(dc: Handle, palette: Handle, background: i32) -> Handle;
    pub fn RealizePalette(dc: Handle) -> u32;
    pub fn DeleteObject(object: Handle) -> i32;
    pub fn CreateCompatibleDC(dc: Handle) -> Handle;
    pub fn DeleteDC(dc: Handle) -> i32;
    pub fn SelectObject(dc: Handle, object: Handle) -> Handle;
    pub fn CreateDIBSection(dc: Handle, info: *const BitmapInfo, usage: u32, bits: *mut *mut u32, section: Handle, offset: u32) -> Handle;
    pub fn CreateRectRgn(x0: i32, y0: i32, x1: i32, y1: i32) -> Handle;
    pub fn CombineRgn(to: Handle, a: Handle, b: Handle, how: i32) -> i32;
    pub fn CreateRoundRectRgn(left: i32, top: i32, right: i32, bottom: i32, w: i32, h: i32) -> Handle;
}

#[cfg_attr(target_arch = "x86", link(name = "winmm", kind = "raw-dylib", import_name_type = "undecorated"))]
#[cfg_attr(not(target_arch = "x86"), link(name = "winmm"))]
unsafe extern "system" {
    pub fn timeBeginPeriod(ms: u32) -> u32;
    pub fn timeEndPeriod(ms: u32) -> u32;
}
