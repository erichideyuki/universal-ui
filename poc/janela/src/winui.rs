//! O pintor do WinUI 3 (`docs\temas.md` §6.1): no Windows 11 com um Windows App Runtime instalado, os controles do
//! sistema se desenham fora da tela e nós copiamos a imagem. O WinUI só empresta a aparência; foco, teclado, medidas
//! e o texto continuam nossos.
//!
//! Tudo é carregado em tempo de execução (`LoadLibraryA` e `GetProcAddress`), para o mesmo executável continuar
//! abrindo no Windows 95: sem as funções, sem o pacote do runtime ou com qualquer passo falhando, `Painter::start`
//! devolve `None` e o tema desenha tudo sozinho.
//!
//! O XAML roda numa thread própria, com o laço de mensagens dela: a thread da janela pede as imagens e espera a
//! resposta, sem bombear mensagens no meio de uma chamada da aplicação. Os passos:
//!
//! 1. a dependência dinâmica do Windows 11 (`TryCreatePackageDependency` e `AddPackageDependency`, no `kernelbase`)
//!    põe o pacote do runtime no grafo de pacotes do processo, sem o bootstrapper do Windows App SDK;
//! 2. a fila de despacho, a `Application` com o `XamlControlsResources` (os estilos Fluent) e o XAML da thread;
//! 3. uma XAML island (`DesktopWindowXamlSource`) numa janela nossa, fora da área visível da tela;
//! 4. a cada pedido, o XAML dos controles (`XamlReader.Load`), o estado de cada um (`VisualStateManager.GoToState`)
//!    e a imagem de cada um (`RenderTargetBitmap`), em BGRA pré-multiplicado.
//!
//! As interfaces são chamadas pela vtable, com os IIDs e a ordem dos métodos tirados dos `.winmd` do próprio pacote.
use crate::canvas::Image;
use alloc::string::String;
use alloc::vec::Vec;
use core::ffi::c_void;
use core::ptr::{null, null_mut};

type P = *mut c_void;
type Hr = i32;
type Handle = isize;

/// Um controle a desenhar: o nome dele no XAML (`x:Name`), o estado visual (vazio: o que o XAML já define) e a
/// escala em milésimos (1000: o tamanho do WinUI).
pub type Part<'a> = (&'a str, &'a str, u32);

/// Quanto esperar, depois de carregar os controles, para as animações de entrada do Fluent acabarem.
const SETTLE_MS: u32 = 400;
/// Quanto esperar depois de pôr os controles nos estados pedidos (as transições de cor do Fluent são de 83 ms).
const STATE_MS: u32 = 150;

#[repr(C)]
#[derive(Clone, Copy)]
struct Guid(u32, u16, u16, [u8; 8]);

const IID_IASYNCINFO: Guid = Guid(0x00000036, 0, 0, [0xC0, 0, 0, 0, 0, 0, 0, 0x46]);
const IID_IBUFFER_BYTE_ACCESS: Guid = Guid(0x905A0FEF, 0xBC53, 0x11DF, [0x8C, 0x49, 0x00, 0x1E, 0x4F, 0xC6, 0x86, 0xDA]);
const IID_DISPATCHER_QUEUE_CONTROLLER_STATICS: Guid = Guid(0xF18D6145, 0x722B, 0x593D, [0xBC, 0xF2, 0xA6, 0x1E, 0x71, 0x3F, 0x00, 0x37]);
const IID_APPLICATION_FACTORY: Guid = Guid(0x9FD96657, 0x5294, 0x5A65, [0xA1, 0xDB, 0x4F, 0xEA, 0x14, 0x35, 0x97, 0xDA]);
const IID_IUNKNOWN: Guid = Guid(0x00000000, 0, 0, [0xC0, 0, 0, 0, 0, 0, 0, 0x46]);
const IID_IINSPECTABLE: Guid = Guid(0xAF86E2E0, 0xB12D, 0x4C6A, [0x9C, 0x5A, 0xD7, 0xAA, 0x65, 0x10, 0x1E, 0x90]);
const IID_XAML_METADATA_PROVIDER: Guid = Guid(0xA96251F0, 0x2214, 0x5D53, [0x87, 0x46, 0xCE, 0x99, 0xA2, 0x59, 0x3C, 0xD7]);
const IID_APPLICATION: Guid = Guid(0x06A8F4E7, 0x1146, 0x55AF, [0x82, 0x0D, 0xEB, 0xD5, 0x56, 0x43, 0xB0, 0x21]);
const IID_RESOURCE_DICTIONARY: Guid = Guid(0x1B690975, 0xA710, 0x5783, [0xA6, 0xE1, 0x15, 0x83, 0x6F, 0x61, 0x86, 0xC2]);
const IID_WINDOWS_XAML_MANAGER_STATICS: Guid = Guid(0x56CB591D, 0xDE97, 0x539F, [0x88, 0x1D, 0x8C, 0xCD, 0xC4, 0x4F, 0xA6, 0xC4]);
const IID_DESKTOP_WINDOW_XAML_SOURCE_FACTORY: Guid = Guid(0x7D2DB617, 0x14E7, 0x5D49, [0xAE, 0xEC, 0xAE, 0x10, 0x88, 0x7E, 0x59, 0x5D]);
const IID_DESKTOP_SITE_BRIDGE: Guid = Guid(0xF0AE8750, 0x905C, 0x50A2, [0x8A, 0x12, 0x45, 0x45, 0xC6, 0x24, 0x5B, 0xB4]);
const IID_XAML_READER_STATICS: Guid = Guid(0x82A4CD9E, 0x435E, 0x5AEB, [0x8C, 0x4F, 0x30, 0x0C, 0xEC, 0xE4, 0x5C, 0xAE]);
const IID_UI_ELEMENT: Guid = Guid(0xC3C01020, 0x320C, 0x5CF6, [0x9D, 0x24, 0xD3, 0x96, 0xBB, 0xFA, 0x4D, 0x8B]);
const IID_FRAMEWORK_ELEMENT: Guid = Guid(0xFE08F13D, 0xDC6A, 0x5495, [0xAD, 0x44, 0xC2, 0xD8, 0xD2, 0x18, 0x63, 0xB0]);
const IID_CONTROL: Guid = Guid(0x857D6E8A, 0xD45A, 0x5C69, [0xA9, 0x9C, 0xBF, 0x6A, 0x5C, 0x54, 0xFB, 0x38]);
const IID_VISUAL_STATE_MANAGER_STATICS: Guid = Guid(0xA4D5147D, 0x88C3, 0x57ED, [0xAD, 0x83, 0x24, 0x5D, 0xF5, 0xF6, 0xB5, 0x0D]);
const IID_RENDER_TARGET_BITMAP: Guid = Guid(0xCF10407D, 0xFA8B, 0x57A3, [0x95, 0x74, 0x71, 0x05, 0x29, 0xAE, 0x0B, 0x04]);

/// As versões do runtime tentadas, da mais nova para a mais velha (a island precisa da 1.4 ou mais nova). O número
/// é o `Major` da versão do pacote, que não segue o nome: o 1.8 é o 8000.
const RUNTIMES: [(&str, u16); 6] = [
    ("Microsoft.WindowsAppRuntime.1.8_8wekyb3d8bbwe", 8000),
    ("Microsoft.WindowsAppRuntime.1.7_8wekyb3d8bbwe", 7000),
    ("Microsoft.WindowsAppRuntime.1.6_8wekyb3d8bbwe", 6000),
    ("Microsoft.WindowsAppRuntime.1.5_8wekyb3d8bbwe", 5000),
    ("Microsoft.WindowsAppRuntime.1.4_8wekyb3d8bbwe", 4000),
    ("Microsoft.WindowsAppRuntime.2_8wekyb3d8bbwe", 2),
];

#[repr(C)]
struct RectInt32 {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}

#[repr(C)]
struct Msg {
    hwnd: Handle,
    message: u32,
    wparam: usize,
    lparam: isize,
    time: u32,
    pt: [i32; 2],
}

#[link(name = "kernel32", kind = "raw-dylib", import_name_type = "undecorated")]
unsafe extern "system" {
    fn LoadLibraryA(name: *const u8) -> Handle;
    fn GetProcAddress(module: Handle, name: *const u8) -> *const c_void;
    fn CreateThread(security: *const c_void, stack: usize, start: unsafe extern "system" fn(P) -> u32, param: P, flags: u32, id: *mut u32) -> Handle;
    fn CreateEventA(security: *const c_void, manual: i32, initial: i32, name: *const u8) -> Handle;
    fn SetEvent(event: Handle) -> i32;
    fn WaitForSingleObject(handle: Handle, ms: u32) -> u32;
    fn GetTickCount() -> u32;
}

#[link(name = "user32", kind = "raw-dylib", import_name_type = "undecorated")]
unsafe extern "system" {
    fn PeekMessageA(msg: *mut Msg, hwnd: Handle, min: u32, max: u32, remove: u32) -> i32;
    fn TranslateMessage(msg: *const Msg) -> i32;
    fn DispatchMessageA(msg: *const Msg) -> isize;
    fn MsgWaitForMultipleObjects(count: u32, handles: *const Handle, all: i32, ms: u32, mask: u32) -> u32;
    fn CreateWindowExA(ex: u32, class: *const u8, title: *const u8, style: u32, x: i32, y: i32, w: i32, h: i32, parent: Handle, menu: Handle, instance: Handle, param: *const c_void) -> Handle;
}

/// As funções que só existem nos Windows novos, achadas em tempo de execução.
struct Api {
    create_string: unsafe extern "system" fn(*const u16, u32, *mut P) -> Hr,
    delete_string: unsafe extern "system" fn(P) -> Hr,
    factory: unsafe extern "system" fn(P, *const Guid, *mut P) -> Hr,
    activate: unsafe extern "system" fn(P, *mut P) -> Hr,
    error_info: unsafe extern "system" fn(*mut P) -> Hr,
}

static mut API: Option<Api> = None;

fn api() -> &'static Api {
    unsafe { (*(&raw const API)).as_ref().unwrap() }
}

unsafe fn proc_(module: Handle, name: &[u8]) -> Option<*const c_void> {
    let f = unsafe { GetProcAddress(module, name.as_ptr()) };
    if f.is_null() { None } else { Some(f) }
}

/// Um passo que falhou: o nome dele e o HRESULT.
type Fail = (&'static str, Hr);
type Res<T> = Result<T, Fail>;

fn check(step: &'static str, hr: Hr) -> Res<()> {
    if hr < 0 { Err((step, hr)) } else { Ok(()) }
}

/// Um objeto COM, liberado ao sair de escopo.
struct Com(P);

impl Drop for Com {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                let f: unsafe extern "system" fn(P) -> u32 = core::mem::transmute(slot(self.0, 2));
                f(self.0);
            }
        }
    }
}

unsafe fn slot(o: P, i: usize) -> *const c_void {
    unsafe { *(*(o as *const *const *const c_void)).add(i) }
}

impl Com {
    fn qi(&self, step: &'static str, iid: &Guid) -> Res<Com> {
        let mut out = null_mut();
        unsafe {
            let f: unsafe extern "system" fn(P, *const Guid, *mut P) -> Hr = core::mem::transmute(slot(self.0, 0));
            check(step, f(self.0, iid, &mut out))?;
        }
        Ok(Com(out))
    }
    /// Um método sem argumentos que devolve um objeto (as propriedades `get_X` e os métodos `X()`).
    fn get(&self, step: &'static str, i: usize) -> Res<Com> {
        let mut out = null_mut();
        unsafe {
            let f: unsafe extern "system" fn(P, *mut P) -> Hr = core::mem::transmute(slot(self.0, i));
            check(step, f(self.0, &mut out))?;
        }
        Ok(Com(out))
    }
    /// Um método que recebe um objeto e não devolve nada (`put_X`, `Append`).
    fn put(&self, step: &'static str, i: usize, v: &Com) -> Res<()> {
        unsafe {
            let f: unsafe extern "system" fn(P, P) -> Hr = core::mem::transmute(slot(self.0, i));
            check(step, f(self.0, v.0))
        }
    }
    /// Um método que recebe uma string e devolve um objeto (`Load`, `FindName`).
    fn call_str(&self, step: &'static str, i: usize, s: &str) -> Res<Com> {
        let hs = HString::new(s);
        let mut out = null_mut();
        unsafe {
            let f: unsafe extern "system" fn(P, P, *mut P) -> Hr = core::mem::transmute(slot(self.0, i));
            check(step, f(self.0, hs.0, &mut out))?;
        }
        Ok(Com(out))
    }
    fn get_u32(&self, step: &'static str, i: usize) -> Res<u32> {
        let mut out = 0u32;
        unsafe {
            let f: unsafe extern "system" fn(P, *mut u32) -> Hr = core::mem::transmute(slot(self.0, i));
            check(step, f(self.0, &mut out))?;
        }
        Ok(out)
    }
}

struct HString(P);

impl HString {
    fn new(s: &str) -> HString {
        let w: Vec<u16> = s.encode_utf16().collect();
        let mut h = null_mut();
        unsafe { (api().create_string)(w.as_ptr(), w.len() as u32, &mut h) };
        HString(h)
    }
}

impl Drop for HString {
    fn drop(&mut self) {
        unsafe { (api().delete_string)(self.0) };
    }
}

fn factory(step: &'static str, class: &str, iid: &Guid) -> Res<Com> {
    let name = HString::new(class);
    let mut out = null_mut();
    check(step, unsafe { (api().factory)(name.0, iid, &mut out) })?;
    Ok(Com(out))
}

fn activate(step: &'static str, class: &str) -> Res<Com> {
    let name = HString::new(class);
    let mut out = null_mut();
    check(step, unsafe { (api().activate)(name.0, &mut out) })?;
    Ok(Com(out))
}

/// Cria um objeto de uma classe que pode ser estendida, sem estender (`CreateInstance(null, &inner)`).
fn compose(step: &'static str, class: &str, iid: &Guid) -> Res<Com> {
    let f = factory(step, class, iid)?;
    let (mut inner, mut out) = (null_mut(), null_mut());
    unsafe {
        let call: unsafe extern "system" fn(P, P, *mut P, *mut P) -> Hr = core::mem::transmute(slot(f.0, 6));
        check(step, call(f.0, null_mut(), &mut inner, &mut out))?;
    }
    drop(Com(inner));
    Ok(Com(out))
}

/// Entrega as mensagens da thread (o XAML e a composição vivem delas).
fn pump() {
    let mut msg = Msg { hwnd: 0, message: 0, wparam: 0, lparam: 0, time: 0, pt: [0, 0] };
    unsafe {
        while PeekMessageA(&mut msg, 0, 0, 0, 1) != 0 {
            TranslateMessage(&msg);
            DispatchMessageA(&msg);
        }
    }
}

/// Espera uma operação assíncrona terminar, bombeando as mensagens.
fn wait(step: &'static str, op: &Com) -> Res<()> {
    let info = op.qi(step, &IID_IASYNCINFO)?;
    let start = unsafe { GetTickCount() };
    loop {
        let status = info.get_u32(step, 7)?;
        match status {
            0 => {}
            1 => return Ok(()),
            _ => {
                let code = info.get_u32(step, 8).unwrap_or(0);
                return Err((step, code as i32));
            }
        }
        if unsafe { GetTickCount() }.wrapping_sub(start) > 5000 {
            return Err((step, 0x800705B4u32 as i32)); // tempo esgotado
        }
        unsafe { MsgWaitForMultipleObjects(0, null(), 0, 10, 0x04FF) };
        pump();
    }
}

// ---------------------------------------------------------------------------------------------------- a Application

/// O objeto de fora da `Application` agregada: o IUnknown que controla o objeto inteiro e a interface
/// `IXamlMetadataProvider`, que repassa ao provedor dos controles do WinUI. Vive até o processo acabar.
#[repr(C)]
struct Outer {
    unknown: *const [usize; 6],
    provider: *const [usize; 9],
    refs: u32,
    inner: P,
    mux: P,
}

fn same(a: &Guid, b: &Guid) -> bool {
    a.0 == b.0 && a.1 == b.1 && a.2 == b.2 && a.3 == b.3
}

unsafe extern "system" fn outer_qi(this: P, iid: *const Guid, out: *mut P) -> Hr {
    unsafe {
        let o = this as *mut Outer;
        let iid = &*iid;
        if same(iid, &IID_IUNKNOWN) || same(iid, &IID_IINSPECTABLE) {
            *out = o as P;
        } else if same(iid, &IID_XAML_METADATA_PROVIDER) {
            *out = &raw mut (*o).provider as P;
        } else if !(*o).inner.is_null() {
            let f: unsafe extern "system" fn(P, *const Guid, *mut P) -> Hr = core::mem::transmute(slot((*o).inner, 0));
            return f((*o).inner, iid, out);
        } else {
            *out = null_mut();
            return 0x80004002u32 as i32; // E_NOINTERFACE
        }
        (*o).refs += 1;
        0
    }
}

unsafe extern "system" fn outer_add(this: P) -> u32 {
    unsafe {
        let o = this as *mut Outer;
        (*o).refs += 1;
        (*o).refs
    }
}

unsafe extern "system" fn outer_release(this: P) -> u32 {
    // nunca libera: a Application vive até o fim do processo
    unsafe {
        let o = this as *mut Outer;
        (*o).refs = (*o).refs.saturating_sub(1).max(1);
        (*o).refs
    }
}

unsafe extern "system" fn outer_iids(_: P, count: *mut u32, iids: *mut P) -> Hr {
    unsafe {
        *count = 0;
        *iids = null_mut();
    }
    0
}

unsafe extern "system" fn outer_name(this: P, name: *mut P) -> Hr {
    unsafe {
        let o = this as *mut Outer;
        let f: unsafe extern "system" fn(P, *mut P) -> Hr = core::mem::transmute(slot((*o).inner, 4));
        f((*o).inner, name)
    }
}

unsafe extern "system" fn outer_trust(_: P, level: *mut i32) -> Hr {
    unsafe { *level = 0 };
    0
}

/// Do ponteiro da interface `IXamlMetadataProvider` para o objeto (ela é o segundo campo).
fn from_provider(this: P) -> P {
    (this as usize - core::mem::size_of::<usize>()) as P
}

unsafe extern "system" fn prov_qi(this: P, iid: *const Guid, out: *mut P) -> Hr {
    unsafe { outer_qi(from_provider(this), iid, out) }
}
unsafe extern "system" fn prov_add(this: P) -> u32 {
    unsafe { outer_add(from_provider(this)) }
}
unsafe extern "system" fn prov_release(this: P) -> u32 {
    unsafe { outer_release(from_provider(this)) }
}
unsafe extern "system" fn prov_name(this: P, name: *mut P) -> Hr {
    unsafe { outer_name(from_provider(this), name) }
}

/// `TypeName`, passado por valor: o nome (HSTRING) e o tipo (primitivo, metadado, customizado).
#[repr(C)]
struct TypeName {
    name: P,
    kind: i32,
}

unsafe extern "system" fn prov_type(this: P, t: TypeName, out: *mut P) -> Hr {
    unsafe {
        let mux = (*(from_provider(this) as *mut Outer)).mux;
        let f: unsafe extern "system" fn(P, TypeName, *mut P) -> Hr = core::mem::transmute(slot(mux, 6));
        f(mux, t, out)
    }
}

unsafe extern "system" fn prov_type_by_name(this: P, name: P, out: *mut P) -> Hr {
    unsafe {
        let mux = (*(from_provider(this) as *mut Outer)).mux;
        let f: unsafe extern "system" fn(P, P, *mut P) -> Hr = core::mem::transmute(slot(mux, 7));
        f(mux, name, out)
    }
}

unsafe extern "system" fn prov_xmlns(this: P, count: *mut u32, defs: *mut P) -> Hr {
    unsafe {
        let mux = (*(from_provider(this) as *mut Outer)).mux;
        let f: unsafe extern "system" fn(P, *mut u32, *mut P) -> Hr = core::mem::transmute(slot(mux, 8));
        f(mux, count, defs)
    }
}

static mut UNKNOWN_VT: [usize; 6] = [0; 6];
static mut PROVIDER_VT: [usize; 9] = [0; 9];

impl Outer {
    fn new(mux: Com) -> *mut Outer {
        unsafe {
            UNKNOWN_VT = [
                outer_qi as *const () as usize,
                outer_add as *const () as usize,
                outer_release as *const () as usize,
                outer_iids as *const () as usize,
                outer_name as *const () as usize,
                outer_trust as *const () as usize,
            ];
            PROVIDER_VT = [
                prov_qi as *const () as usize,
                prov_add as *const () as usize,
                prov_release as *const () as usize,
                outer_iids as *const () as usize,
                prov_name as *const () as usize,
                outer_trust as *const () as usize,
                prov_type as *const () as usize,
                prov_type_by_name as *const () as usize,
                prov_xmlns as *const () as usize,
            ];
            let mux_ptr = mux.0;
            core::mem::forget(mux);
            alloc::boxed::Box::into_raw(alloc::boxed::Box::new(Outer {
                unknown: &raw const UNKNOWN_VT,
                provider: &raw const PROVIDER_VT,
                refs: 1,
                inner: null_mut(),
                mux: mux_ptr,
            }))
        }
    }
}

/// O que a thread do XAML mantém vivo.
struct Xaml {
    _queue: Com,
    _app: Com,
    _manager: Com,
    source: Com,
    reader: Com,
    states: Com,
}

fn init(log: &mut String) -> Res<Xaml> {
    unsafe {
        let combase = LoadLibraryA(b"combase.dll\0".as_ptr());
        let kernelbase = LoadLibraryA(b"kernelbase.dll\0".as_ptr());
        if combase == 0 || kernelbase == 0 {
            return Err(("combase/kernelbase", 0));
        }
        let need = |m, n: &[u8]| proc_(m, n).ok_or(("GetProcAddress", 0));
        let ro_init: unsafe extern "system" fn(u32) -> Hr = core::mem::transmute(need(combase, b"RoInitialize\0")?);
        let try_create: unsafe extern "system" fn(P, *const u16, u64, u32, u32, *const u16, u32, *mut *mut u16) -> Hr =
            core::mem::transmute(need(kernelbase, b"TryCreatePackageDependency\0")?);
        let add: unsafe extern "system" fn(*const u16, i32, u32, *mut P, *mut *mut u16) -> Hr =
            core::mem::transmute(need(kernelbase, b"AddPackageDependency\0")?);
        API = Some(Api {
            create_string: core::mem::transmute(need(combase, b"WindowsCreateString\0")?),
            delete_string: core::mem::transmute(need(combase, b"WindowsDeleteString\0")?),
            factory: core::mem::transmute(need(combase, b"RoGetActivationFactory\0")?),
            activate: core::mem::transmute(need(combase, b"RoActivateInstance\0")?),
            error_info: core::mem::transmute(need(combase, b"GetRestrictedErrorInfo\0")?),
        });
        check("RoInitialize", ro_init(0))?;

        // 1. o runtime no grafo de pacotes do processo
        let mut found = false;
        for (family, major) in RUNTIMES {
            let w: Vec<u16> = family.encode_utf16().chain([0]).collect();
            let mut id = null_mut();
            // versão mínima (major.0.0.0), arquitetura x86, vida do processo, sem opções
            if try_create(null_mut(), w.as_ptr(), (major as u64) << 48, 2, 0, null(), 0, &mut id) < 0 {
                continue;
            }
            let (mut ctx, mut full) = (null_mut(), null_mut());
            if add(id, 0, 0, &mut ctx, &mut full) >= 0 {
                log.push_str("runtime: ");
                let mut i = 0;
                while *full.add(i) != 0 {
                    log.push(char::from_u32(*full.add(i) as u32).unwrap_or('?'));
                    i += 1;
                }
                log.push_str("\r\n");
                found = true;
                break;
            }
        }
        if !found {
            return Err(("nenhum Windows App Runtime", 0));
        }

        // 2. a fila de despacho, a Application com os estilos Fluent e o XAML da thread
        let statics = factory("DispatcherQueueController", "Microsoft.UI.Dispatching.DispatcherQueueController", &IID_DISPATCHER_QUEUE_CONTROLLER_STATICS)?;
        let queue = statics.get("CreateOnCurrentThread", 7)?;
        // a nossa Application: agrega a do WinUI e responde IXamlMetadataProvider com o provedor dos controles,
        // como faz a classe App que o compilador de XAML gera; sem isso os estilos Fluent não carregam
        let mux = activate("XamlControlsXamlMetaDataProvider", "Microsoft.UI.Xaml.XamlTypeInfo.XamlControlsXamlMetaDataProvider")?;
        let mux = mux.qi("IXamlMetadataProvider", &IID_XAML_METADATA_PROVIDER)?;
        let outer = Outer::new(mux);
        let app = {
            let f = factory("Application", "Microsoft.UI.Xaml.Application", &IID_APPLICATION_FACTORY)?;
            let (mut inner, mut out) = (null_mut(), null_mut());
            let call: unsafe extern "system" fn(P, P, *mut P, *mut P) -> Hr = core::mem::transmute(slot(f.0, 6));
            check("Application (agregada)", call(f.0, outer as P, &mut inner, &mut out))?;
            (*outer).inner = inner;
            Com(out)
        };
        let wxm = factory("WindowsXamlManager", "Microsoft.UI.Xaml.Hosting.WindowsXamlManager", &IID_WINDOWS_XAML_MANAGER_STATICS)?;
        let manager = wxm.get("InitializeForCurrentThread", 6)?;
        let iapp = app.qi("IApplication", &IID_APPLICATION)?;
        let mut res = iapp.get("Application.Resources", 6)?;
        if res.0.is_null() {
            let d = activate("ResourceDictionary", "Microsoft.UI.Xaml.ResourceDictionary")?;
            iapp.put("put_Resources", 7, &d)?;
            res = d;
        }
        let res = res.qi("IResourceDictionary", &IID_RESOURCE_DICTIONARY)?;
        let merged = res.get("MergedDictionaries", 8)?;
        let fluent = activate("XamlControlsResources", "Microsoft.UI.Xaml.Controls.XamlControlsResources")?;
        let fluent = fluent.qi("XamlControlsResources como ResourceDictionary", &IID_RESOURCE_DICTIONARY)?;
        merged.put("MergedDictionaries.Append", 13, &fluent)?;

        // 3. a island numa janela nossa, fora da tela
        let hwnd = CreateWindowExA(0x0800_0080, b"STATIC\0".as_ptr(), b"\0".as_ptr(), 0x9000_0000, -32000, -32000, 1600, 1200, 0, 0, 0, null());
        if hwnd == 0 {
            return Err(("CreateWindowEx", 0));
        }
        let udk = LoadLibraryA(b"Microsoft.Internal.FrameworkUdk.dll\0".as_ptr());
        let window_id: unsafe extern "system" fn(Handle, *mut u64) -> Hr =
            core::mem::transmute(proc_(udk, b"Windowing_GetWindowIdFromWindow\0").ok_or(("Windowing_GetWindowIdFromWindow", 0))?);
        let mut id = 0u64;
        check("GetWindowIdFromWindow", window_id(hwnd, &mut id))?;
        let source = compose("DesktopWindowXamlSource", "Microsoft.UI.Xaml.Hosting.DesktopWindowXamlSource", &IID_DESKTOP_WINDOW_XAML_SOURCE_FACTORY)?;
        let initialize: unsafe extern "system" fn(P, u64) -> Hr = core::mem::transmute(slot(source.0, 17));
        check("DesktopWindowXamlSource.Initialize", initialize(source.0, id))?;
        let bridge = source.get("SiteBridge", 11)?.qi("IDesktopSiteBridge", &IID_DESKTOP_SITE_BRIDGE)?;
        let resize: unsafe extern "system" fn(P, RectInt32) -> Hr = core::mem::transmute(slot(bridge.0, 13));
        check("MoveAndResize", resize(bridge.0, RectInt32 { x: 0, y: 0, w: 1600, h: 1200 }))?;
        let show: unsafe extern "system" fn(P) -> Hr = core::mem::transmute(slot(bridge.0, 17));
        check("Show", show(bridge.0))?;

        let reader = factory("XamlReader", "Microsoft.UI.Xaml.Markup.XamlReader", &IID_XAML_READER_STATICS)?;
        let states = factory("VisualStateManager", "Microsoft.UI.Xaml.VisualStateManager", &IID_VISUAL_STATE_MANAGER_STATICS)?;
        Ok(Xaml { _queue: queue, _app: app, _manager: manager, source, reader, states })
    }
}

/// Pede ao XAML a imagem de um elemento que está na island, na escala pedida (em milésimos). Devolve o
/// `RenderTargetBitmap` e a operação, que termina no próximo quadro.
fn start_capture(element: &Com, scale: u32) -> Res<(Com, Com)> {
    let rtb = activate("RenderTargetBitmap", "Microsoft.UI.Xaml.Media.Imaging.RenderTargetBitmap")?;
    let rtb = rtb.qi("IRenderTargetBitmap", &IID_RENDER_TARGET_BITMAP)?;
    let ui = element.qi("IUIElement", &IID_UI_ELEMENT)?;
    let action = Com(unsafe {
        let mut out = null_mut();
        if scale == 1000 {
            let f: unsafe extern "system" fn(P, P, *mut P) -> Hr = core::mem::transmute(slot(rtb.0, 8));
            check("RenderAsync", f(rtb.0, ui.0, &mut out))?;
        } else {
            // o tamanho do elemento depois do layout, vezes a escala: o XAML desenha os vetores nesse tamanho
            let fe = element.qi("IFrameworkElement", &IID_FRAMEWORK_ELEMENT)?;
            let (mut w, mut h) = (0f64, 0f64);
            let get: unsafe extern "system" fn(P, *mut f64) -> Hr = core::mem::transmute(slot(fe.0, 13));
            check("ActualWidth", get(fe.0, &mut w))?;
            let get: unsafe extern "system" fn(P, *mut f64) -> Hr = core::mem::transmute(slot(fe.0, 14));
            check("ActualHeight", get(fe.0, &mut h))?;
            let k = scale as f64 / 1000.0;
            let (sw, sh) = ((w * k + 0.5) as i32, (h * k + 0.5) as i32);
            let f: unsafe extern "system" fn(P, P, i32, i32, *mut P) -> Hr = core::mem::transmute(slot(rtb.0, 9));
            check("RenderAsync (escala)", f(rtb.0, ui.0, sw.max(1), sh.max(1), &mut out))?;
        }
        out
    });
    Ok((rtb, action))
}

/// Os pixels de um `RenderTargetBitmap` já desenhado, depois de `GetPixelsAsync` terminar.
fn pixels(rtb: &Com, op: &Com) -> Res<Image> {
    let w = rtb.get_u32("PixelWidth", 6)? as i32;
    let h = rtb.get_u32("PixelHeight", 7)? as i32;
    let buffer = op.get("GetResults", 8)?;
    let len = buffer.get_u32("IBuffer.Length", 7)? as usize;
    let access = buffer.qi("IBufferByteAccess", &IID_IBUFFER_BYTE_ACCESS)?;
    let mut bytes: *mut u8 = null_mut();
    unsafe {
        let f: unsafe extern "system" fn(P, *mut *mut u8) -> Hr = core::mem::transmute(slot(access.0, 3));
        check("IBufferByteAccess.Buffer", f(access.0, &mut bytes))?;
    }
    let n = (w * h) as usize;
    if len < n * 4 {
        return Err(("tamanho do buffer", len as i32));
    }
    let src = unsafe { core::slice::from_raw_parts(bytes as *const u32, n) };
    Ok(Image { w, h, px: src.to_vec() })
}

/// As imagens de todos os elementos. Os pedidos saem juntos e terminam no mesmo quadro, em vez de um quadro
/// por elemento.
fn capture(found: &[(Com, u32)]) -> Res<Vec<Image>> {
    let mut jobs = Vec::new();
    for (e, scale) in found {
        jobs.push(start_capture(e, *scale)?);
    }
    for (_, action) in &jobs {
        wait("RenderAsync", action)?;
    }
    let mut ops = Vec::new();
    for (rtb, _) in &jobs {
        ops.push(rtb.get("GetPixelsAsync", 10)?);
    }
    let mut out = Vec::new();
    for ((rtb, _), op) in jobs.iter().zip(&ops) {
        wait("GetPixelsAsync", op)?;
        out.push(pixels(rtb, op)?);
    }
    Ok(out)
}

fn render(x: &Xaml, markup: &str, parts: &[Part], log: &mut String) -> Res<Vec<Image>> {
    let root = x.reader.call_str("XamlReader.Load", 6, markup)?;
    let ui = root.qi("raiz como IUIElement", &IID_UI_ELEMENT)?;
    x.source.put("put_Content", 7, &ui)?;
    let fe = root.qi("raiz como IFrameworkElement", &IID_FRAMEWORK_ELEMENT)?;
    // espera o conteúdo entrar na árvore (IsLoaded) e as animações de entrada do Fluent acabarem (o tique do
    // checkbox, a alça do switch)
    let start = unsafe { GetTickCount() };
    loop {
        pump();
        let mut loaded = 0u8;
        unsafe {
            let f: unsafe extern "system" fn(P, *mut u8) -> Hr = core::mem::transmute(slot(fe.0, 59));
            f(fe.0, &mut loaded);
        }
        if loaded != 0 || unsafe { GetTickCount() }.wrapping_sub(start) > 3000 {
            break;
        }
        unsafe { MsgWaitForMultipleObjects(0, null(), 0, 10, 0x04FF) };
    }
    settle(SETTLE_MS);
    let mut found = Vec::new();
    for &(name_of, _, scale) in parts {
        let e = fe.call_str("FindName", 77, name_of)?;
        if e.0.is_null() {
            return Err(("FindName: nome que não existe", 0));
        }
        found.push((e, scale));
    }
    // os estados pedidos, todos de uma vez, e uma espera curta para as transições de cor (83 ms no Fluent)
    for (i, &(name_of, state, _)) in parts.iter().enumerate() {
        if state.is_empty() {
            continue;
        }
        let control = found[i].0.qi("IControl", &IID_CONTROL)?;
        let name = HString::new(state);
        let mut ok = 0u8;
        unsafe {
            let f: unsafe extern "system" fn(P, P, P, u8, *mut u8) -> Hr = core::mem::transmute(slot(x.states.0, 10));
            check("GoToState", f(x.states.0, control.0, name.0, 0, &mut ok))?;
        }
        if ok == 0 {
            log.push_str("GoToState recusou: ");
            log.push_str(state);
            log.push_str(" em ");
            log.push_str(name_of);
            log.push_str("\r\n");
        }
    }
    settle(STATE_MS);
    capture(&found)
}

/// Bombeia as mensagens por `ms` milissegundos.
fn settle(ms: u32) {
    let start = unsafe { GetTickCount() };
    while unsafe { GetTickCount() }.wrapping_sub(start) < ms {
        unsafe { MsgWaitForMultipleObjects(0, null(), 0, 10, 0x04FF) };
        pump();
    }
}

// ---------------------------------------------------------------------------------------------------- a thread

struct Shared {
    request: Handle,
    done: Handle,
    ok: bool,
    log: String,
    markup: String,
    parts: Vec<(String, String, u32)>,
    reply: Option<Vec<Image>>,
}

fn note(log: &mut String, (step, hr): Fail) {
    log.push_str("falhou: ");
    log.push_str(step);
    log.push_str(" (0x");
    for i in (0..8).rev() {
        log.push(char::from_digit((hr as u32 >> (i * 4)) & 15, 16).unwrap_or('?'));
    }
    log.push_str(")");
    // a mensagem que o WinRT deixou na thread, se deixou
    if let Some(api) = unsafe { (*(&raw const API)).as_ref() } {
        let mut info = null_mut();
        if unsafe { (api.error_info)(&mut info) } == 0 && !info.is_null() {
            let info = Com(info);
            let (mut desc, mut code, mut restricted, mut sid) = (null_mut::<u16>(), 0i32, null_mut::<u16>(), null_mut::<u16>());
            unsafe {
                let f: unsafe extern "system" fn(P, *mut *mut u16, *mut i32, *mut *mut u16, *mut *mut u16) -> Hr =
                    core::mem::transmute(slot(info.0, 3));
                f(info.0, &mut desc, &mut code, &mut restricted, &mut sid);
            }
            for s in [restricted, desc] {
                if !s.is_null() {
                    log.push_str(" | ");
                    let mut i = 0;
                    while unsafe { *s.add(i) } != 0 {
                        log.push(char::from_u32(unsafe { *s.add(i) } as u32).unwrap_or('?'));
                        i += 1;
                    }
                }
            }
        }
    }
    log.push_str("\r\n");
}

unsafe extern "system" fn thread(param: P) -> u32 {
    let sh = unsafe { &mut *(param as *mut Shared) };
    let start = unsafe { GetTickCount() };
    let xaml = match init(&mut sh.log) {
        Ok(x) => x,
        Err(f) => {
            note(&mut sh.log, f);
            unsafe { SetEvent(sh.done) };
            return 1;
        }
    };
    sh.log.push_str("iniciar o XAML: ");
    crate::rt::number(&mut sh.log, unsafe { GetTickCount() }.wrapping_sub(start));
    sh.log.push_str(" ms\r\n");
    sh.ok = true;
    unsafe { SetEvent(sh.done) };
    loop {
        let r = unsafe { MsgWaitForMultipleObjects(1, &sh.request, 0, 0xFFFF_FFFF, 0x04FF) };
        if r == 0 {
            let parts: Vec<Part> = sh.parts.iter().map(|(n, s, k)| (n.as_str(), s.as_str(), *k)).collect();
            sh.reply = match render(&xaml, &sh.markup, &parts, &mut sh.log) {
                Ok(v) => Some(v),
                Err(f) => {
                    note(&mut sh.log, f);
                    None
                }
            };
            unsafe { SetEvent(sh.done) };
        }
        pump();
    }
}

/// O pintor: a thread do XAML, pronta para desenhar.
pub struct Painter {
    shared: *mut Shared,
}

impl Painter {
    /// Sobe o XAML numa thread própria e espera ele ficar pronto. `None` se não houver como (Windows antigo, sem o
    /// runtime, qualquer passo falhando); `log` diz o que aconteceu.
    pub fn start(log: &mut String) -> Option<Painter> {
        unsafe {
            let k = LoadLibraryA(b"kernelbase.dll\0".as_ptr());
            if k == 0 || proc_(k, b"TryCreatePackageDependency\0").is_none() {
                log.push_str("sem a dependência dinâmica de pacotes (só no Windows 11)\r\n");
                return None;
            }
            let shared = alloc::boxed::Box::into_raw(alloc::boxed::Box::new(Shared {
                request: CreateEventA(null(), 0, 0, null()),
                done: CreateEventA(null(), 0, 0, null()),
                ok: false,
                log: String::new(),
                markup: String::new(),
                parts: Vec::new(),
                reply: None,
            }));
            let mut id = 0;
            if CreateThread(null(), 0, thread, shared as P, 0, &mut id) == 0 {
                return None;
            }
            WaitForSingleObject((*shared).done, 0xFFFF_FFFF);
            log.push_str(&(*shared).log);
            (*shared).log.clear();
            // se falhou, a thread terminou; o bloco compartilhado fica, é pouco e só uma vez
            if (*shared).ok { Some(Painter { shared }) } else { None }
        }
    }

    /// Desenha os controles de `markup` (XAML com a raiz e os `x:Name`) e devolve a imagem de cada parte pedida.
    pub fn render(&mut self, markup: &str, parts: &[Part], log: &mut String) -> Option<Vec<Image>> {
        unsafe {
            let sh = &mut *self.shared;
            sh.markup.clear();
            sh.markup.push_str(markup);
            sh.parts = parts.iter().map(|p| (String::from(p.0), String::from(p.1), p.2)).collect();
            SetEvent(sh.request);
            WaitForSingleObject(sh.done, 0xFFFF_FFFF);
            log.push_str(&sh.log);
            sh.log.clear();
            sh.reply.take()
        }
    }
}
