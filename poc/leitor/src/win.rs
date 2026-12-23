// SPDX-License-Identifier: MPL-2.0

//! The functions of Windows this program calls, as published.

use std::ffi::c_void;

pub type Handle = isize;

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

#[link(name = "kernel32")]
unsafe extern "system" {
    pub fn GetModuleHandleW(name: *const u16) -> Handle;
}

#[link(name = "user32")]
unsafe extern "system" {
    pub fn RegisterClassW(class: *const WndClassW) -> u16;
    pub fn CreateWindowExW(extended: u32, class: *const u16, title: *const u16, style: u32, x: i32, y: i32, w: i32, h: i32, parent: Handle, menu: Handle, instance: Handle, data: *const c_void) -> Handle;
    pub fn DefWindowProcW(hwnd: Handle, message: u32, w: usize, l: isize) -> isize;
    pub fn GetMessageW(message: *mut Msg, hwnd: Handle, first: u32, last: u32) -> i32;
    pub fn TranslateMessage(message: *const Msg) -> i32;
    pub fn DispatchMessageW(message: *const Msg) -> isize;
    pub fn PostQuitMessage(code: i32);
    pub fn PostMessageW(hwnd: Handle, message: u32, w: usize, l: isize) -> i32;
    pub fn ShowWindow(hwnd: Handle, how: i32) -> i32;
    pub fn IsZoomed(hwnd: Handle) -> i32;
    pub fn InvalidateRect(hwnd: Handle, rect: *const [i32; 4], erase: i32) -> i32;
    pub fn SetWindowPos(hwnd: Handle, after: Handle, x: i32, y: i32, w: i32, h: i32, flags: u32) -> i32;
    pub fn ScreenToClient(hwnd: Handle, point: *mut [i32; 2]) -> i32;
    pub fn LoadCursorW(instance: Handle, name: usize) -> Handle;
    pub fn SystemParametersInfoW(action: u32, number: u32, data: *mut c_void, flags: u32) -> i32;
}

/// UTF-16 with a zero at the end.
pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}
