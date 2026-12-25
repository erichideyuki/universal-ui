// SPDX-License-Identifier: MPL-2.0

//! The functions of Windows used by the comparison, as published at learn.microsoft.com.

#![allow(missing_docs, clippy::upper_case_acronyms)]

pub type Handle = isize;
pub type Rect = [i32; 4];
pub type Procedure = unsafe extern "system" fn(Handle, u32, usize, isize) -> isize;

#[repr(C)]
pub struct Class {
    pub style: u32,
    pub procedure: Procedure,
    pub extra: [i32; 2],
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
    pub w: usize,
    pub l: isize,
    pub time: u32,
    pub point: [i32; 2],
}

/// `BITMAPINFO`, 32 bits a pixel and the first row on top.
#[repr(C)]
pub struct Info {
    pub size: u32,
    pub width: i32,
    pub height: i32,
    pub planes_bits: u32,
    pub rest: [u32; 7],
}

impl Info {
    pub fn new(width: i32, height: i32) -> Info {
        Info { size: 40, width, height: -height, planes_bits: 32 << 16 | 1, rest: [0; 7] }
    }
}

/// `PROCESS_MEMORY_COUNTERS_EX`.
#[repr(C)]
#[derive(Default)]
pub struct Memory {
    pub size: u32,
    pub faults: u32,
    /// Peak working set, working set, pools, page file, peak of it, private usage.
    pub counts: [usize; 9],
}

#[link(name = "user32")]
unsafe extern "system" {
    pub fn RegisterClassW(class: *const Class) -> u16;
    pub fn CreateWindowExW(extended: u32, class: *const u16, title: *const u16, style: u32, x: i32, y: i32, w: i32, h: i32, parent: Handle, menu: Handle, instance: Handle, data: *const u8) -> Handle;
    pub fn SetLayeredWindowAttributes(hwnd: Handle, key: u32, alpha: u8, flags: u32) -> i32;
    pub fn DestroyWindow(hwnd: Handle) -> i32;
    pub fn ShowWindow(hwnd: Handle, how: i32) -> i32;
    pub fn DefWindowProcW(hwnd: Handle, message: u32, w: usize, l: isize) -> isize;
    pub fn PeekMessageW(m: *mut Msg, hwnd: Handle, first: u32, last: u32, remove: u32) -> i32;
    pub fn TranslateMessage(m: *const Msg) -> i32;
    pub fn DispatchMessageW(m: *const Msg) -> isize;
    pub fn SendMessageW(hwnd: Handle, message: u32, w: usize, l: isize) -> isize;
    pub fn RedrawWindow(hwnd: Handle, r: *const Rect, region: Handle, flags: u32) -> i32;
    pub fn GetWindowRect(hwnd: Handle, r: *mut Rect) -> i32;
    pub fn GetSystemMetrics(index: i32) -> i32;
    pub fn GetForegroundWindow() -> Handle;
    pub fn CreateDesktopW(name: *const u16, device: *const u16, mode: *const u8, flags: u32, access: u32, security: *const u8) -> Handle;
    pub fn SetThreadDesktop(desktop: Handle) -> i32;
    pub fn GetGuiResources(process: Handle, what: u32) -> u32;
    pub fn GetDC(hwnd: Handle) -> Handle;
    pub fn ReleaseDC(hwnd: Handle, dc: Handle) -> i32;
}

#[link(name = "gdi32")]
unsafe extern "system" {
    pub fn CreateCompatibleDC(dc: Handle) -> Handle;
    pub fn CreateDIBSection(dc: Handle, info: *const Info, usage: u32, bits: *mut *mut u32, section: Handle, offset: u32) -> Handle;
    pub fn SelectObject(dc: Handle, object: Handle) -> Handle;
    pub fn DeleteDC(dc: Handle) -> i32;
    pub fn DeleteObject(object: Handle) -> i32;
    pub fn BitBlt(dc: Handle, x: i32, y: i32, w: i32, h: i32, from: Handle, sx: i32, sy: i32, how: u32) -> i32;
    pub fn GetPixel(dc: Handle, x: i32, y: i32) -> u32;
    pub fn GdiFlush() -> i32;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    pub fn GetModuleHandleW(name: *const u16) -> Handle;
    pub fn GetCurrentProcess() -> Handle;
    pub fn GetCurrentThread() -> Handle;
    pub fn SetProcessAffinityMask(process: Handle, mask: usize) -> i32;
    pub fn SetPriorityClass(process: Handle, class: u32) -> i32;
    pub fn SetProcessInformation(process: Handle, class: i32, info: *const [u32; 3], size: u32) -> i32;
    pub fn QueryThreadCycleTime(thread: Handle, cycles: *mut u64) -> i32;
    pub fn GetProcessTimes(process: Handle, created: *mut u64, ended: *mut u64, kernel: *mut u64, user: *mut u64) -> i32;
    pub fn GetSystemTimePreciseAsFileTime(now: *mut u64);
    pub fn K32GetProcessMemoryInfo(process: Handle, memory: *mut Memory, size: u32) -> i32;
}

pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

pub fn module() -> Handle {
    // SAFETY: the module of the program.
    unsafe { GetModuleHandleW(std::ptr::null()) }
}
