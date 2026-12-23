// SPDX-License-Identifier: MPL-2.0

//! The functions of Windows this crate calls, as published.

pub type Handle = isize;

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

#[link(name = "user32")]
unsafe extern "system" {
    pub fn GetDC(hwnd: Handle) -> Handle;
    pub fn ReleaseDC(hwnd: Handle, dc: Handle) -> i32;
}

#[link(name = "gdi32")]
unsafe extern "system" {
    pub fn CreateFontW(height: i32, width: i32, escapement: i32, orientation: i32, weight: i32, italic: u32, underline: u32, strike: u32, charset: u32, precision: u32, clip: u32, quality: u32, pitch: u32, face: *const u16) -> Handle;
    pub fn CreateCompatibleDC(dc: Handle) -> Handle;
    pub fn CreateDIBSection(dc: Handle, info: *const BitmapInfo, usage: u32, bits: *mut *mut u32, section: Handle, offset: u32) -> Handle;
    pub fn SelectObject(dc: Handle, object: Handle) -> Handle;
    pub fn DeleteObject(object: Handle) -> i32;
    pub fn DeleteDC(dc: Handle) -> i32;
    pub fn SetBkMode(dc: Handle, mode: i32) -> i32;
    pub fn SetTextColor(dc: Handle, color: u32) -> u32;
    pub fn TextOutW(dc: Handle, x: i32, y: i32, text: *const u16, len: i32) -> i32;
    pub fn GetTextMetricsW(dc: Handle, metrics: *mut [i32; 16]) -> i32;
    pub fn GetTextExtentPoint32W(dc: Handle, text: *const u16, len: i32, size: *mut [i32; 2]) -> i32;
    pub fn GetTextFaceW(dc: Handle, len: i32, name: *mut u16) -> i32;
    pub fn GdiFlush() -> i32;
}

/// UTF-16 with a zero at the end.
pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}
