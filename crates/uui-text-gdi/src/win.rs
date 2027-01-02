// SPDX-License-Identifier: MPL-2.0

//! The functions of Windows this crate calls, as published.
//!
//! On x86 they are bound without the import libraries of the Windows SDK, so
//! that a program for Windows 95 needs only the Rust toolchain.

use alloc::string::String;
use alloc::vec::Vec;

use crate::Ask;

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

#[cfg_attr(target_arch = "x86", link(name = "user32", kind = "raw-dylib", import_name_type = "undecorated"))]
#[cfg_attr(not(target_arch = "x86"), link(name = "user32"))]
unsafe extern "system" {
    pub fn GetDC(hwnd: Handle) -> Handle;
    pub fn ReleaseDC(hwnd: Handle, dc: Handle) -> i32;
}

#[cfg_attr(target_arch = "x86", link(name = "kernel32", kind = "raw-dylib", import_name_type = "undecorated"))]
#[cfg_attr(not(target_arch = "x86"), link(name = "kernel32"))]
unsafe extern "system" {
    pub fn GetVersion() -> u32;
}

#[cfg_attr(target_arch = "x86", link(name = "gdi32", kind = "raw-dylib", import_name_type = "undecorated"))]
#[cfg_attr(not(target_arch = "x86"), link(name = "gdi32"))]
unsafe extern "system" {
    fn CreateFontW(height: i32, width: i32, escapement: i32, orientation: i32, weight: i32, italic: u32, underline: u32, strike: u32, charset: u32, precision: u32, clip: u32, quality: u32, pitch: u32, face: *const u16) -> Handle;
    fn CreateFontA(height: i32, width: i32, escapement: i32, orientation: i32, weight: i32, italic: u32, underline: u32, strike: u32, charset: u32, precision: u32, clip: u32, quality: u32, pitch: u32, face: *const u8) -> Handle;
    pub fn CreateCompatibleDC(dc: Handle) -> Handle;
    pub fn CreateDIBSection(dc: Handle, info: *const BitmapInfo, usage: u32, bits: *mut *mut u32, section: Handle, offset: u32) -> Handle;
    pub fn SelectObject(dc: Handle, object: Handle) -> Handle;
    pub fn DeleteObject(object: Handle) -> i32;
    pub fn DeleteDC(dc: Handle) -> i32;
    pub fn SetBkMode(dc: Handle, mode: i32) -> i32;
    pub fn SetTextColor(dc: Handle, color: u32) -> u32;
    pub fn TextOutW(dc: Handle, x: i32, y: i32, text: *const u16, len: i32) -> i32;
    fn GetTextMetricsW(dc: Handle, metrics: *mut [i32; 16]) -> i32;
    fn GetTextMetricsA(dc: Handle, metrics: *mut [i32; 16]) -> i32;
    pub fn GetTextExtentPoint32W(dc: Handle, text: *const u16, len: i32, size: *mut [i32; 2]) -> i32;
    fn GetTextFaceW(dc: Handle, len: i32, name: *mut u16) -> i32;
    fn GetTextFaceA(dc: Handle, len: i32, name: *mut u8) -> i32;
    pub fn GdiFlush() -> i32;
}

/// A font of a face. Windows 95 has only the narrow one of each pair of
/// functions below: there the wide one answers 0.
///
/// # Safety
///
/// The font is to be deleted.
pub unsafe fn create_font(face: &str, ask: &Ask, quality: u32) -> Handle {
    let name: Vec<u16> = face.encode_utf16().chain([0]).collect();
    // SAFETY: a name that ends in zero.
    let font = unsafe { CreateFontW(ask.height, 0, 0, 0, ask.weight, ask.italic.into(), ask.underline.into(), ask.strike.into(), 1, 0, 0, quality, pitch(ask), name.as_ptr()) };
    // SAFETY: as here.
    if font == 0 { unsafe { create_font_a(face, ask, quality) } } else { font }
}

/// A face with a name out of the first 256 characters is not found.
pub unsafe fn create_font_a(face: &str, ask: &Ask, quality: u32) -> Handle {
    let name: Vec<u8> = face.chars().map(|c| u8::try_from(c).unwrap_or(b'?')).chain([0]).collect();
    // SAFETY: a name that ends in zero.
    unsafe { CreateFontA(ask.height, 0, 0, 0, ask.weight, ask.italic.into(), ask.underline.into(), ask.strike.into(), 1, 0, 0, quality, pitch(ask), name.as_ptr()) }
}

/// The family without serifs, for when the system has to choose.
fn pitch(ask: &Ask) -> u32 {
    0x20 | if ask.fixed_pitch { 1 } else { 2 }
}

/// The face of the font in a DC.
pub unsafe fn text_face(dc: Handle) -> String {
    let mut name = [0u16; 32];
    // SAFETY: as long as told.
    let len = unsafe { GetTextFaceW(dc, 32, name.as_mut_ptr()) };
    if len == 0 {
        // SAFETY: the same.
        return unsafe { text_face_a(dc) };
    }
    char::decode_utf16(name.into_iter().take_while(|c| *c != 0)).map(|c| c.unwrap_or(char::REPLACEMENT_CHARACTER)).collect()
}

pub unsafe fn text_face_a(dc: Handle) -> String {
    let mut name = [0u8; 32];
    // SAFETY: as long as told.
    unsafe { GetTextFaceA(dc, 32, name.as_mut_ptr()) };
    name.into_iter().take_while(|c| *c != 0).map(char::from).collect()
}

/// `TEXTMETRIC`, whose first eleven numbers are the same in both families.
pub unsafe fn text_metrics(dc: Handle) -> [i32; 16] {
    let mut tm = [0; 16];
    // SAFETY: 64 bytes, more than the structure has.
    if unsafe { GetTextMetricsW(dc, &mut tm) } == 0 {
        // SAFETY: the same.
        return unsafe { text_metrics_a(dc) };
    }
    tm
}

pub unsafe fn text_metrics_a(dc: Handle) -> [i32; 16] {
    let mut tm = [0; 16];
    // SAFETY: 64 bytes, more than the structure has.
    unsafe { GetTextMetricsA(dc, &mut tm) };
    // its four characters are half as long: the kind of font and its characters go to where the wide one has them
    (tm[13], tm[14]) = (tm[12], tm[13]);
    tm
}
