// SPDX-License-Identifier: MPL-2.0

//! The few COM types both interfaces need, and the system functions, all found
//! at run time: a system without them still starts the program.

use alloc::vec::Vec;
use core::ffi::c_void;
use core::ptr::null_mut;

/// Result of a COM method.
pub type Hr = i32;
/// Any COM pointer, seen as its table of methods.
pub type This = *mut *const c_void;

pub const S_OK: Hr = 0;
pub const S_FALSE: Hr = 1;
pub const E_NOTIMPL: Hr = 0x8000_4001_u32.cast_signed();
pub const E_NOINTERFACE: Hr = 0x8000_4002_u32.cast_signed();
pub const E_POINTER: Hr = 0x8000_4003_u32.cast_signed();
pub const E_FAIL: Hr = 0x8000_4005_u32.cast_signed();
pub const E_ACCESSDENIED: Hr = 0x8007_0005_u32.cast_signed();
pub const E_INVALIDARG: Hr = 0x8007_0057_u32.cast_signed();
pub const DISP_E_MEMBERNOTFOUND: Hr = 0x8002_0003_u32.cast_signed();
/// The node is gone, or the window is.
pub const NOT_AVAILABLE: Hr = 0x8004_0201_u32.cast_signed();
pub const NOT_ENABLED: Hr = 0x8004_0200_u32.cast_signed();
pub const INVALID_OPERATION: Hr = 0x8013_1509_u32.cast_signed();

pub const VT_EMPTY: u16 = 0;
pub const VT_I4: u16 = 3;
pub const VT_R8: u16 = 5;
pub const VT_BSTR: u16 = 8;
pub const VT_DISPATCH: u16 = 9;
pub const VT_BOOL: u16 = 11;
pub const VT_UNKNOWN: u16 = 13;
pub const VT_ARRAY: u16 = 0x2000;

/// Interface id.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Guid(u32, u16, u16, [u8; 8]);

impl Guid {
    /// From the usual notation, without the hyphens.
    pub const fn new(v: u128) -> Guid {
        Guid((v >> 96) as u32, (v >> 80) as u16, (v >> 64) as u16, (v as u64).to_be_bytes())
    }
}

pub const IID_UNKNOWN: Guid = Guid::new(0x00000000_0000_0000_c000_000000000046);
pub const IID_DISPATCH: Guid = Guid::new(0x00020400_0000_0000_c000_000000000046);
pub const IID_ENUM_VARIANT: Guid = Guid::new(0x00020404_0000_0000_c000_000000000046);
pub const IID_ACCESSIBLE: Guid = Guid::new(0x618736e0_3c3d_11cf_810c_00aa00389b71);
const LIBID_ACCESSIBILITY: Guid = Guid::new(0x1ea4dbf0_3c3b_11cf_810c_00aa00389b71);

/// `VARIANT`. The data is in pointers instead of a union with a `double`, which
/// keeps the size and lets it be passed by value in 32 bits too.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Variant {
    pub vt: u16,
    reserved: [u16; 3],
    data: [usize; 2],
}

impl Variant {
    pub const EMPTY: Variant = Variant { vt: VT_EMPTY, reserved: [0; 3], data: [0; 2] };

    fn word(vt: u16, v: usize) -> Variant {
        Variant { vt, data: [v, 0], ..Variant::EMPTY }
    }

    pub fn int(v: i32) -> Variant {
        Variant::word(VT_I4, v.cast_unsigned() as usize)
    }

    pub fn bool(v: bool) -> Variant {
        Variant::word(VT_BOOL, if v { 0xFFFF } else { 0 })
    }

    pub fn double(v: f64) -> Variant {
        let bits = v.to_bits();
        #[cfg(target_pointer_width = "64")]
        let data = [bits as usize, 0];
        #[cfg(target_pointer_width = "32")]
        let data = [bits as usize, (bits >> 32) as usize];
        Variant { vt: VT_R8, data, ..Variant::EMPTY }
    }

    pub fn pointer<T>(vt: u16, p: *mut T) -> Variant {
        Variant::word(vt, p as usize)
    }

    pub fn as_int(&self) -> Option<i32> {
        (self.vt == VT_I4).then_some(self.data[0] as i32)
    }

    pub fn as_bool(&self) -> Option<bool> {
        (self.vt == VT_BOOL).then_some(self.data[0] as u16 != 0)
    }
}

/// `SAFEARRAYBOUND`.
#[repr(C)]
pub struct Bound {
    count: u32,
    first: i32,
}

#[cfg_attr(target_arch = "x86", link(name = "kernel32", kind = "raw-dylib", import_name_type = "undecorated"))]
#[cfg_attr(not(target_arch = "x86"), link(name = "kernel32", kind = "raw-dylib"))]
unsafe extern "system" {
    fn LoadLibraryA(name: *const u8) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
}

/// Functions of one library: `required` ones, without which there is none, and
/// `optional` ones, newer.
macro_rules! library {
    ($(#[$doc:meta])* $name:ident, $file:literal {
        $($field:ident = $export:literal fn($($arg:ty),*) $(-> $out:ty)?;)*
    } optional {
        $($late:ident = $lexport:literal fn($($larg:ty),*) $(-> $lout:ty)?;)*
    }) => {
        $(#[$doc])*
        #[derive(Clone, Copy)]
        #[allow(dead_code)]
        pub struct $name {
            $(pub $field: unsafe extern "system" fn($($arg),*) $(-> $out)?,)*
            $(pub $late: Option<unsafe extern "system" fn($($larg),*) $(-> $lout)?>,)*
        }

        impl $name {
            pub fn load() -> Option<$name> {
                // SAFETY: the names end in zero; each address found is of the
                // function whose published signature the field has, and the
                // library is never released.
                unsafe {
                    let module = LoadLibraryA(concat!($file, "\0").as_ptr());
                    if module.is_null() {
                        return None;
                    }
                    Some($name {
                        $($field: {
                            let f = GetProcAddress(module, concat!($export, "\0").as_ptr());
                            if f.is_null() {
                                return None;
                            }
                            core::mem::transmute::<*mut c_void, unsafe extern "system" fn($($arg),*) $(-> $out)?>(f)
                        },)*
                        $($late: core::mem::transmute::<*mut c_void, Option<unsafe extern "system" fn($($larg),*) $(-> $lout)?>>(
                            GetProcAddress(module, concat!($lexport, "\0").as_ptr()),
                        ),)*
                    })
                }
            }
        }
    };
}

library! {
    /// Strings and arrays of Automation.
    OleAut, "oleaut32.dll" {
    alloc_string = "SysAllocStringLen" fn(*const u16, u32) -> *mut u16;
    free_string = "SysFreeString" fn(*mut u16);
    string_length = "SysStringLen" fn(*mut u16) -> u32;
    create_array = "SafeArrayCreate" fn(u16, u32, *const Bound) -> *mut c_void;
    put_element = "SafeArrayPutElement" fn(*mut c_void, *const i32, *const c_void) -> Hr;
    destroy_array = "SafeArrayDestroy" fn(*mut c_void) -> Hr;
    load_library = "LoadRegTypeLib" fn(*const Guid, u16, u16, u32, *mut This) -> Hr;
    names = "DispGetIDsOfNames" fn(This, *const *const u16, u32, *mut i32) -> Hr;
    invoke = "DispInvoke" fn(This, This, i32, u16, *mut c_void, *mut Variant, *mut c_void, *mut u32) -> Hr;
    } optional {
    }
}

library! {
    /// The apartment of the window's thread.
    Ole, "ole32.dll" {
    initialize = "CoInitialize" fn(*mut c_void) -> Hr;
    } optional {
    }
}

library! {
    /// UI Automation, the side of the provider.
    UiaCore, "uiautomationcore.dll" {
    return_provider = "UiaReturnRawElementProvider" fn(isize, usize, isize, This) -> isize;
    host_provider = "UiaHostProviderFromHwnd" fn(isize, *mut This) -> Hr;
    listening = "UiaClientsAreListening" fn() -> i32;
    raise = "UiaRaiseAutomationEvent" fn(This, i32) -> Hr;
    raise_property = "UiaRaiseAutomationPropertyChangedEvent" fn(This, i32, Variant, Variant) -> Hr;
    raise_structure = "UiaRaiseStructureChangedEvent" fn(This, i32, *mut i32, i32) -> Hr;
    not_supported = "UiaGetReservedNotSupportedValue" fn(*mut This) -> Hr;
    mixed = "UiaGetReservedMixedAttributeValue" fn(*mut This) -> Hr;
    } optional {
    notify = "UiaRaiseNotificationEvent" fn(This, i32, i32, *mut u16, *mut u16) -> Hr;
    }
}

library! {
    /// MSAA.
    OleAcc, "oleacc.dll" {
    from_object = "LresultFromObject" fn(*const Guid, usize, This) -> isize;
    from_window = "AccessibleObjectFromWindow" fn(isize, u32, *const Guid, *mut This) -> Hr;
    } optional {
    }
}

library! {
    /// The state of the window, and the events of MSAA, which Windows 95 only has
    /// with the MSAA update.
    User, "user32.dll" {
    zoomed = "IsZoomed" fn(isize) -> i32;
    iconic = "IsIconic" fn(isize) -> i32;
    style = "GetWindowLongA" fn(isize, i32) -> i32;
    } optional {
    notify = "NotifyWinEvent" fn(u32, isize, i32, i32);
    hooked = "IsWinEventHookInstalled" fn(u32) -> i32;
    }
}

impl OleAut {
    /// A string the caller frees.
    pub fn string(&self, text: &str) -> *mut u16 {
        let wide: Vec<u16> = text.encode_utf16().collect();
        // SAFETY: the pointer is valid for the length given.
        unsafe { (self.alloc_string)(wide.as_ptr(), wide.len() as u32) }
    }

    pub fn text(&self, text: &str) -> Variant {
        Variant::pointer(VT_BSTR, self.string(text))
    }

    /// Frees the string, the array or the object of a variant made here.
    pub fn free(&self, v: Variant) {
        // SAFETY: a variant of these kinds, made here, owns one string, one
        // array or one reference.
        unsafe {
            match v.vt {
                VT_BSTR => (self.free_string)(v.data[0] as *mut u16),
                k if k & VT_ARRAY != 0 => _ = (self.destroy_array)(v.data[0] as *mut c_void),
                VT_UNKNOWN | VT_DISPATCH => release(v.data[0] as This),
                _ => {}
            }
        }
    }

    /// Reads a string of a caller, which keeps it.
    ///
    /// # Safety
    /// `s` is null or a valid string of Automation.
    pub unsafe fn read(&self, s: *mut u16) -> alloc::string::String {
        if s.is_null() {
            return alloc::string::String::new();
        }
        // SAFETY: by the contract, and the length comes from the string itself.
        let units = unsafe { core::slice::from_raw_parts(s, (self.string_length)(s) as usize) };
        alloc::string::String::from_utf16_lossy(units)
    }

    fn array<T>(&self, vt: u16, items: &[T], element: impl Fn(&T) -> *const c_void) -> *mut c_void {
        // SAFETY: one dimension with as many places as items; each element is
        // what the function asks for its type, and it makes its own copy.
        unsafe {
            let a = (self.create_array)(vt, 1, &Bound { count: items.len() as u32, first: 0 });
            if !a.is_null() {
                for (i, item) in items.iter().enumerate() {
                    (self.put_element)(a, &(i as i32), element(item));
                }
            }
            a
        }
    }

    pub fn ints(&self, items: &[i32]) -> *mut c_void {
        self.array(VT_I4, items, |i| (&raw const *i).cast())
    }

    pub fn doubles(&self, items: &[f64]) -> *mut c_void {
        self.array(VT_R8, items, |i| (&raw const *i).cast())
    }

    /// Takes the references given.
    pub fn objects(&self, items: &[This]) -> *mut c_void {
        // an object goes by its pointer, not by the address of the pointer
        let a = self.array(VT_UNKNOWN, items, |i| (*i).cast());
        for i in items {
            // SAFETY: the array has its own reference; this one was given.
            unsafe { release(*i) };
        }
        a
    }

    /// The type information of `IAccessible`, for clients that call by name.
    pub fn accessible_type(&self) -> Option<This> {
        // SAFETY: the third method after `IUnknown` of `ITypeLib` is
        // `GetTypeInfoOfGuid`, with this signature.
        unsafe {
            let mut library: This = null_mut();
            if (self.load_library)(&LIBID_ACCESSIBILITY, 1, 1, 0, &mut library) < 0 || library.is_null() {
                return None;
            }
            type Find = unsafe extern "system" fn(This, *const Guid, *mut This) -> Hr;
            let find = core::mem::transmute::<*const c_void, Find>(*(*library).cast::<*const c_void>().add(6));
            let mut info: This = null_mut();
            find(library, &IID_ACCESSIBLE, &mut info);
            release(library);
            (!info.is_null()).then_some(info)
        }
    }
}

/// Drops a reference.
///
/// # Safety
/// `p` is null or a valid COM pointer with a reference to give.
pub unsafe fn release(p: This) {
    if !p.is_null() {
        // SAFETY: by the contract; `Release` is the third method of any object.
        unsafe {
            let f = core::mem::transmute::<*const c_void, unsafe extern "system" fn(This) -> u32>(*(*p).cast::<*const c_void>().add(2));
            f(p);
        }
    }
}

/// A table of methods.
#[repr(transparent)]
pub struct Table<const N: usize>(pub [*const c_void; N]);

// SAFETY: it only holds addresses of functions.
unsafe impl<const N: usize> Sync for Table<N> {}

/// Puts the answer of a method in its place; an error leaves it empty.
///
/// # Safety
/// `out` is null or valid for writing a `T`, for which all zeros is a value.
pub unsafe fn answer<T>(out: *mut T, value: impl FnOnce() -> Result<T, Hr>) -> Hr {
    if out.is_null() {
        return E_POINTER;
    }
    // SAFETY: by the contract.
    unsafe {
        out.write_bytes(0, 1);
        match value() {
            Ok(v) => {
                out.write(v);
                S_OK
            }
            Err(e) => e,
        }
    }
}

/// The answer of a method that does something.
pub fn attempt(work: impl FnOnce() -> Result<(), Hr>) -> Hr {
    work().err().unwrap_or(S_OK)
}
