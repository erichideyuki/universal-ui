// SPDX-License-Identifier: MPL-2.0

//! Texts of the code page of the system, for a window of ANSI (`IsWindowUnicode`), as those of Delphi 7.

#[link(name = "kernel32")]
unsafe extern "system" {
    fn MultiByteToWideChar(page: u32, flags: u32, from: *const u8, len: i32, to: *mut u16, room: i32) -> i32;
    fn WideCharToMultiByte(page: u32, flags: u32, from: *const u16, len: i32, to: *mut u8, room: i32, other: *const u8, used: *mut i32) -> i32;
    fn IsDBCSLeadByte(byte: u8) -> i32;
}

/// `CP_ACP`.
const PAGE: u32 = 0;

pub fn read(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return String::new();
    }
    // no page has more units than bytes
    let mut out = vec![0u16; bytes.len()];
    // SAFETY: both lengths are those of the buffers.
    let n = unsafe { MultiByteToWideChar(PAGE, 0, bytes.as_ptr(), bytes.len() as i32, out.as_mut_ptr(), out.len() as i32) };
    String::from_utf16_lossy(&out[..n.max(0) as usize])
}

pub fn write(text: &str) -> Vec<u8> {
    let units: Vec<u16> = text.encode_utf16().collect();
    if units.is_empty() {
        return Vec::new();
    }
    // four is the most of a character, in UTF-8 as the page of the system
    let mut out = vec![0u8; units.len() * 4];
    // SAFETY: both lengths are those of the buffers.
    let n = unsafe { WideCharToMultiByte(PAGE, 0, units.as_ptr(), units.len() as i32, out.as_mut_ptr(), out.len() as i32, std::ptr::null(), std::ptr::null_mut()) };
    out.truncate(n.max(0) as usize);
    out
}

/// It is the first half of a character.
pub fn is_lead(byte: u8) -> bool {
    // SAFETY: only asks.
    unsafe { IsDBCSLeadByte(byte) != 0 }
}

#[cfg(test)]
mod tests {
    #[test]
    fn there_and_back() {
        for text in ["", "plain", "a\u{e7}\u{e3}o"] {
            let bytes = super::write(text);
            // a page without these letters has a question mark in their place
            assert!(super::read(&bytes) == text || bytes.contains(&b'?'), "{text}");
        }
    }
}
