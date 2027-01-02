// SPDX-License-Identifier: MPL-2.0

//! What is used of FreeType and of Fontconfig, by their published interfaces.

use std::ffi::{c_char, c_int, c_long, c_short, c_uchar, c_uint, c_ulong, c_ushort, c_void};

#[repr(C)]
pub struct Bitmap {
    pub rows: c_uint,
    pub width: c_uint,
    pub pitch: c_int,
    pub buffer: *mut u8,
    pub grays: c_ushort,
    pub mode: c_uchar,
    palette_mode: c_uchar,
    palette: *mut c_void,
}

/// `FT_GlyphSlotRec`, up to what is read.
#[repr(C)]
pub struct Slot {
    library: *mut c_void,
    face: *mut c_void,
    next: *mut c_void,
    index: c_uint,
    generic: [*mut c_void; 2],
    metrics: [c_long; 8],
    linear: [c_long; 2],
    pub advance: [c_long; 2],
    format: c_uint,
    pub bitmap: Bitmap,
    pub left: c_int,
    pub top: c_int,
}

/// `FT_FaceRec`, up to what is read.
#[repr(C)]
pub struct Face {
    counts: [c_long; 2],
    pub flags: c_long,
    pub style: c_long,
    glyphs: c_long,
    family: *mut c_char,
    style_name: *mut c_char,
    sizes: c_int,
    available: *mut c_void,
    charmaps: c_int,
    maps: *mut c_void,
    generic: [*mut c_void; 2],
    bbox: [c_long; 4],
    pub em: c_ushort,
    pub ascender: c_short,
    pub descender: c_short,
    pub height: c_short,
    pub widest: c_short,
    tallest: c_short,
    underline: [c_short; 2],
    pub slot: *mut Slot,
}

#[link(name = "freetype")]
unsafe extern "C" {
    pub fn FT_Init_FreeType(library: *mut *mut c_void) -> c_int;
    pub fn FT_Done_FreeType(library: *mut c_void) -> c_int;
    pub fn FT_New_Face(library: *mut c_void, path: *const c_char, index: c_long, face: *mut *mut Face) -> c_int;
    pub fn FT_Done_Face(face: *mut Face) -> c_int;
    pub fn FT_Set_Char_Size(face: *mut Face, w: c_long, h: c_long, x: c_uint, y: c_uint) -> c_int;
    pub fn FT_Get_Char_Index(face: *mut Face, c: c_ulong) -> c_uint;
    pub fn FT_Load_Glyph(face: *mut Face, glyph: c_uint, flags: i32) -> c_int;
    pub fn FT_Render_Glyph(slot: *mut Slot, mode: c_int) -> c_int;
    pub fn FT_Load_Sfnt_Table(face: *mut Face, tag: c_ulong, at: c_long, data: *mut u8, len: *mut c_ulong) -> c_int;
    pub fn FT_GlyphSlot_Embolden(slot: *mut Slot);
    pub fn FT_GlyphSlot_Oblique(slot: *mut Slot);
}

#[link(name = "fontconfig")]
unsafe extern "C" {
    pub fn FcInit() -> c_int;
    pub fn FcPatternCreate() -> *mut c_void;
    pub fn FcPatternDestroy(p: *mut c_void);
    pub fn FcPatternAddString(p: *mut c_void, object: *const c_char, s: *const c_char) -> c_int;
    pub fn FcPatternAddInteger(p: *mut c_void, object: *const c_char, i: c_int) -> c_int;
    pub fn FcPatternAddBool(p: *mut c_void, object: *const c_char, b: c_int) -> c_int;
    pub fn FcPatternAddCharSet(p: *mut c_void, object: *const c_char, c: *const c_void) -> c_int;
    pub fn FcPatternGetString(p: *mut c_void, object: *const c_char, n: c_int, s: *mut *mut c_char) -> c_int;
    pub fn FcPatternGetInteger(p: *mut c_void, object: *const c_char, n: c_int, i: *mut c_int) -> c_int;
    pub fn FcCharSetCreate() -> *mut c_void;
    pub fn FcCharSetAddChar(c: *mut c_void, character: u32) -> c_int;
    pub fn FcCharSetDestroy(c: *mut c_void);
    pub fn FcConfigSubstitute(config: *mut c_void, p: *mut c_void, kind: c_int) -> c_int;
    pub fn FcDefaultSubstitute(p: *mut c_void);
    pub fn FcFontMatch(config: *mut c_void, p: *mut c_void, result: *mut c_int) -> *mut c_void;
}
